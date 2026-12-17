//! Talking to model providers.
//!
//! Every hosted provider used for the $0 lineup speaks the OpenAI-style
//! `/chat/completions` API, so one client covers them all. Ollama uses its own
//! `/api/chat` so the context window can be set per request (its default is
//! too small for multi-file tasks).

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Api {
    OpenAi,
    Ollama,
}

#[derive(Clone, Debug)]
pub struct Provider {
    pub name: String,
    pub base_url: String,
    pub key_env: Option<String>,
    pub api: Api,
    /// Requests per minute to stay under the free tier's limit.
    pub default_rpm: Option<u32>,
    pub note: &'static str,
}

/// (name, base URL, key variable, requests/min, note)
const KNOWN: &[(&str, &str, &str, u32, &str)] = &[
    (
        "groq",
        "https://api.groq.com/openai/v1",
        "GROQ_API_KEY",
        30,
        "Groq free tier",
    ),
    (
        "nim",
        "https://integrate.api.nvidia.com/v1",
        "NVIDIA_API_KEY",
        40,
        "NVIDIA NIM free developer program",
    ),
    (
        "openrouter",
        "https://openrouter.ai/api/v1",
        "OPENROUTER_API_KEY",
        20,
        "OpenRouter (`:free` models: 50 requests/day in total)",
    ),
    (
        "gemini",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "GEMINI_API_KEY",
        10,
        "Google AI Studio (free tier may train on inputs: public tasks only)",
    ),
    (
        "openai",
        "https://api.openai.com/v1",
        "OPENAI_API_KEY",
        0,
        "OpenAI",
    ),
];

pub fn list() -> Vec<Provider> {
    let mut v: Vec<Provider> = KNOWN
        .iter()
        .map(|(n, _, _, _, _)| lookup(n, None, None).expect("known provider"))
        .collect();
    v.push(lookup("ollama", None, None).expect("ollama"));
    v
}

pub fn lookup(name: &str, base_url: Option<String>, key_env: Option<String>) -> Result<Provider> {
    if name == "ollama" {
        let host = std::env::var("OLLAMA_HOST")
            .ok()
            .filter(|h| !h.is_empty())
            .map(|h| {
                if h.starts_with("http") {
                    h
                } else {
                    format!("http://{h}")
                }
            })
            .unwrap_or_else(|| "http://localhost:11434".into());
        return Ok(Provider {
            name: name.into(),
            base_url: base_url.unwrap_or(host),
            key_env,
            api: Api::Ollama,
            default_rpm: None,
            note: "a model on this machine, via Ollama",
        });
    }
    if name == "custom" {
        let Some(base_url) = base_url else {
            bail!("the `custom` provider needs --base-url (an OpenAI-compatible /v1 URL)");
        };
        return Ok(Provider {
            name: name.into(),
            base_url,
            key_env,
            api: Api::OpenAi,
            default_rpm: None,
            note: "any OpenAI-compatible endpoint",
        });
    }
    let Some(&(n, url, env, rpm, note)) = KNOWN.iter().find(|k| k.0 == name) else {
        let names: Vec<&str> = KNOWN.iter().map(|k| k.0).collect();
        bail!(
            "unknown provider `{name}`; use one of {}, ollama or custom",
            names.join(", ")
        );
    };
    Ok(Provider {
        name: n.into(),
        base_url: base_url.unwrap_or_else(|| url.into()),
        key_env: Some(key_env.unwrap_or_else(|| env.into())),
        api: Api::OpenAi,
        default_rpm: (rpm > 0).then_some(rpm),
        note,
    })
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Settings {
    pub max_tokens: u32,
    pub temperature: Option<f64>,
    pub reasoning_effort: Option<String>,
    /// Ollama only: context window in tokens.
    pub num_ctx: u32,
}

#[derive(Debug)]
pub struct Reply {
    pub content: String,
    pub tokens_in: Option<u64>,
    pub tokens_out: Option<u64>,
    pub stop_reason: Option<String>,
    pub cost_usd: Option<f64>,
    pub raw: Value,
    pub seconds: f64,
}

pub struct Client {
    agent: ureq::Agent,
    provider: Provider,
    key: Option<String>,
    model: String,
    settings: Settings,
    min_interval: Duration,
    last: Option<Instant>,
    retries: u32,
    /// How long to wait after Groq's 413 rate-limit error: one full
    /// tokens-per-minute window.
    window: Duration,
}

impl Client {
    pub fn new(
        provider: Provider,
        model: String,
        settings: Settings,
        rpm: Option<u32>,
        retries: u32,
        timeout: Duration,
    ) -> Result<Client> {
        let key = match &provider.key_env {
            Some(env) => match std::env::var(env) {
                Ok(k) if !k.trim().is_empty() => Some(k.trim().to_string()),
                _ if provider.api == Api::Ollama => None,
                _ => bail!(
                    "set the {env} environment variable to your {} API key",
                    provider.name
                ),
            },
            None => None,
        };
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build()
            .into();
        let min_interval = match rpm.or(provider.default_rpm) {
            Some(r) if r > 0 => Duration::from_secs_f64(60.0 / f64::from(r)),
            _ => Duration::ZERO,
        };
        Ok(Client {
            agent,
            provider,
            key,
            model,
            settings,
            min_interval,
            last: None,
            retries,
            window: Duration::from_secs(60),
        })
    }

    fn pace(&mut self) {
        if let Some(last) = self.last {
            let since = last.elapsed();
            if since < self.min_interval {
                std::thread::sleep(self.min_interval - since);
            }
        }
        self.last = Some(Instant::now());
    }

    fn request_body(&self, system: &str, user: &str) -> (String, Value) {
        let messages = json!([
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ]);
        let s = &self.settings;
        match self.provider.api {
            Api::OpenAi => {
                let mut body = json!({ "model": self.model, "messages": messages });
                // OpenAI's own API wants the newer field name; the others accept max_tokens.
                let field = if self.provider.name == "openai" {
                    "max_completion_tokens"
                } else {
                    "max_tokens"
                };
                body[field] = json!(s.max_tokens);
                if let Some(t) = s.temperature {
                    body["temperature"] = json!(t);
                }
                if let Some(e) = &s.reasoning_effort {
                    body["reasoning_effort"] = json!(e);
                }
                if self.provider.name == "openrouter" {
                    body["usage"] = json!({ "include": true });
                }
                (
                    format!(
                        "{}/chat/completions",
                        self.provider.base_url.trim_end_matches('/')
                    ),
                    body,
                )
            }
            Api::Ollama => {
                let mut options = json!({ "num_ctx": s.num_ctx, "num_predict": s.max_tokens });
                if let Some(t) = s.temperature {
                    options["temperature"] = json!(t);
                }
                (
                    format!("{}/api/chat", self.provider.base_url.trim_end_matches('/')),
                    json!({ "model": self.model, "messages": messages, "stream": false, "options": options }),
                )
            }
        }
    }

    /// One system + user turn. Retries rate limits (429, and Groq's 413
    /// "request too large" rate-limit error) and server errors with backoff,
    /// honouring `Retry-After`.
    pub fn chat(&mut self, system: &str, user: &str) -> Result<Reply> {
        let (url, mut body) = self.request_body(system, user);
        let mut attempt = 0u32;
        loop {
            self.pace();
            let started = Instant::now();
            let mut req = self
                .agent
                .post(&url)
                .header("Content-Type", "application/json");
            if let Some(k) = &self.key {
                req = req.header("Authorization", &format!("Bearer {k}"));
            }
            if self.provider.name == "openrouter" {
                req = req
                    .header(
                        "HTTP-Referer",
                        "https://github.com/Ammar-S-Malik/OxideBench",
                    )
                    .header("X-Title", "OxideBench");
            }
            let backoff = Duration::from_secs((5u64 << attempt.min(5)).min(120));
            let outcome: std::result::Result<(), (String, Option<Duration>)> = match req
                .send_json(&body)
            {
                Err(e) => Err((format!("request failed: {e}"), None)),
                Ok(mut resp) => {
                    let status = resp.status().as_u16();
                    let retry_after = resp
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.trim().parse::<u64>().ok())
                        .map(Duration::from_secs);
                    let text = resp
                        .body_mut()
                        .with_config()
                        .limit(64 * 1024 * 1024)
                        .read_to_string()
                        .context("reading the response")?;
                    if status == 200 {
                        let raw: Value = serde_json::from_str(&text)
                            .with_context(|| format!("response is not JSON: {}", clip(&text)))?;
                        match self.parse(raw, started.elapsed().as_secs_f64()) {
                            Ok(r) => return Ok(r),
                            // e.g. OpenRouter's upstream errors, sent with status 200
                            Err(e) => Err((format!("{e:#}"), None)),
                        }
                    } else if status == 429 || status >= 500 {
                        Err((format!("HTTP {status}: {}", clip(&text)), retry_after))
                    } else if status == 413 && text.contains("rate_limit_exceeded") {
                        // Groq's free tier answers 413 when the prompt plus the
                        // output cap is more than one minute's token budget.
                        // Lower the cap so the request fits; if it can't fit,
                        // wait a full window and try again.
                        match shrink_output_cap(&mut body, &text) {
                            Some(cap) => Err((
                                format!(
                                    "HTTP {status}: request over the per-minute budget; output cap lowered to {cap} tokens"
                                ),
                                Some(Duration::ZERO),
                            )),
                            None => {
                                let wait = retry_after.unwrap_or_default().max(self.window);
                                Err((format!("HTTP {status}: {}", clip(&text)), Some(wait)))
                            }
                        }
                    } else {
                        bail!(
                            "{} returned HTTP {status}: {}",
                            self.provider.name,
                            clip(&text)
                        );
                    }
                }
            };
            let (msg, retry_after) = outcome.unwrap_err();
            if attempt >= self.retries {
                bail!(
                    "{} failed after {} attempts: {msg}",
                    self.provider.name,
                    attempt + 1
                );
            }
            let wait = retry_after.unwrap_or(backoff).min(Duration::from_secs(600));
            eprintln!(
                "    {} : {msg}; retrying in {}s",
                self.provider.name,
                wait.as_secs()
            );
            std::thread::sleep(wait);
            attempt += 1;
        }
    }

    fn parse(&self, raw: Value, seconds: f64) -> Result<Reply> {
        match self.provider.api {
            Api::OpenAi => {
                if raw.get("choices").is_none() {
                    if let Some(err) = raw.get("error") {
                        bail!("provider error: {}", clip(&err.to_string()));
                    }
                    bail!("no choices in the response: {}", clip(&raw.to_string()));
                }
                let choice = &raw["choices"][0];
                let content = choice["message"]["content"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                let usage = &raw["usage"];
                Ok(Reply {
                    content,
                    tokens_in: usage["prompt_tokens"].as_u64(),
                    tokens_out: usage["completion_tokens"].as_u64(),
                    stop_reason: choice["finish_reason"].as_str().map(str::to_string),
                    cost_usd: usage["cost"].as_f64(),
                    raw,
                    seconds,
                })
            }
            Api::Ollama => {
                if let Some(err) = raw.get("error") {
                    bail!("ollama error: {}", clip(&err.to_string()));
                }
                Ok(Reply {
                    content: raw["message"]["content"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    tokens_in: raw["prompt_eval_count"].as_u64(),
                    tokens_out: raw["eval_count"].as_u64(),
                    stop_reason: raw["done_reason"].as_str().map(str::to_string),
                    cost_usd: Some(0.0),
                    raw,
                    seconds,
                })
            }
        }
    }
}

/// Smallest output cap worth asking for after lowering it.
const MIN_OUTPUT_CAP: u64 = 1024;

/// Reads `Limit L, Requested R` from a Groq 413 body and lowers the request's
/// output cap by the excess plus a margin. Returns the new cap, or `None` if
/// the numbers are missing or the cap would drop below [`MIN_OUTPUT_CAP`].
fn shrink_output_cap(body: &mut Value, text: &str) -> Option<u64> {
    let number_after = |label: &str| -> Option<u64> {
        let rest = &text[text.find(label)? + label.len()..];
        let digits: String = rest
            .trim_start()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        digits.parse().ok()
    };
    let limit = number_after("Limit")?;
    let requested = number_after("Requested")?;
    let excess = requested.checked_sub(limit)? + 256;
    let field = ["max_completion_tokens", "max_tokens"]
        .into_iter()
        .find(|f| body.get(*f).is_some())?;
    let cap = body[field].as_u64()?.checked_sub(excess)?;
    if cap < MIN_OUTPUT_CAP {
        return None;
    }
    body[field] = json!(cap);
    Some(cap)
}

fn clip(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= 400 {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(400).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    /// A one-shot HTTP server: answers each connection with the next canned
    /// response and sends back the request it got.
    fn serve(responses: Vec<String>) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for resp in responses {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                let mut len = 0usize;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap();
                    }
                    head.push_str(&line);
                    if line == "\r\n" {
                        break;
                    }
                }
                let mut body = vec![0; len];
                reader.read_exact(&mut body).unwrap();
                tx.send(head + &String::from_utf8(body).unwrap()).unwrap();
                let mut stream = stream;
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });
        (url, rx)
    }

    fn http(status: &str, extra: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n{body}",
            body.len()
        )
    }

    fn body(req: &str) -> Value {
        serde_json::from_str(req.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    fn settings() -> Settings {
        Settings {
            max_tokens: 100,
            temperature: None,
            reasoning_effort: Some("high".into()),
            num_ctx: 8192,
        }
    }

    #[test]
    fn openai_style_retries_429_then_reads_answer() {
        let ok = r#"{"choices":[{"message":{"content":"File: src/lib.rs"},"finish_reason":"stop"}],"usage":{"prompt_tokens":12,"completion_tokens":5}}"#;
        let (url, rx) = serve(vec![
            http("429 Too Many Requests", "Retry-After: 0\r\n", "{}"),
            http("200 OK", "", ok),
        ]);
        // SAFETY: only this test reads this variable.
        unsafe { std::env::set_var("OXB_TEST_KEY", "sk-test") };
        let p = lookup(
            "custom",
            Some(format!("{url}/v1")),
            Some("OXB_TEST_KEY".into()),
        )
        .unwrap();
        let mut c =
            Client::new(p, "m".into(), settings(), None, 2, Duration::from_secs(10)).unwrap();
        let r = c.chat("sys", "user").unwrap();
        assert_eq!(r.content, "File: src/lib.rs");
        assert_eq!((r.tokens_in, r.tokens_out), (Some(12), Some(5)));
        assert_eq!(r.stop_reason.as_deref(), Some("stop"));
        let _first = rx.recv().unwrap();
        let req = rx.recv().unwrap();
        assert!(req.starts_with("POST /v1/chat/completions"));
        assert!(
            req.to_ascii_lowercase()
                .contains("authorization: bearer sk-test")
        );
        assert_eq!(body(&req)["reasoning_effort"], "high");
        assert_eq!(body(&req)["max_tokens"], 100);
        assert!(body(&req).get("temperature").is_none());
    }

    #[test]
    fn rate_limit_413_is_retried() {
        let ok = r#"{"choices":[{"message":{"content":"done"},"finish_reason":"stop"}]}"#;
        let too_large = r#"{"error":{"message":"Request too large","type":"tokens","code":"rate_limit_exceeded"}}"#;
        let (url, _rx) = serve(vec![
            http("413 Payload Too Large", "Retry-After: 0\r\n", too_large),
            http("200 OK", "", ok),
        ]);
        let p = lookup("custom", Some(url), None).unwrap();
        let mut c =
            Client::new(p, "m".into(), settings(), None, 2, Duration::from_secs(10)).unwrap();
        c.window = Duration::from_millis(200);
        let started = std::time::Instant::now();
        assert_eq!(c.chat("s", "u").unwrap().content, "done");
        assert!(started.elapsed() >= Duration::from_millis(200));
    }

    #[test]
    fn oversized_request_gets_a_smaller_output_cap() {
        let ok = r#"{"choices":[{"message":{"content":"done"},"finish_reason":"stop"}]}"#;
        let too_large = r#"{"error":{"message":"Request too large for model `m` on tokens per minute (TPM): Limit 8000, Requested 17760, please reduce your message size","code":"rate_limit_exceeded"}}"#;
        let (url, rx) = serve(vec![
            http("413 Payload Too Large", "", too_large),
            http("200 OK", "", ok),
        ]);
        let p = lookup("custom", Some(url), None).unwrap();
        let mut s = settings();
        s.max_tokens = 16384;
        let mut c = Client::new(p, "m".into(), s, None, 2, Duration::from_secs(10)).unwrap();
        c.window = Duration::from_secs(30);
        let started = std::time::Instant::now();
        assert_eq!(c.chat("s", "u").unwrap().content, "done");
        assert!(started.elapsed() < Duration::from_secs(5), "no window wait");
        let _first = rx.recv().unwrap();
        let second = rx.recv().unwrap();
        assert_eq!(body(&second)["max_tokens"], 16384 - (17760 - 8000) - 256);
    }

    #[test]
    fn shrink_gives_up_below_the_minimum() {
        let mut b = json!({ "max_tokens": 2000 });
        let text = "Limit 8000, Requested 9500";
        assert_eq!(super::shrink_output_cap(&mut b, text), None);
        assert_eq!(b["max_tokens"], 2000);
        let mut b = json!({ "max_completion_tokens": 9000 });
        assert_eq!(
            super::shrink_output_cap(&mut b, "Limit 8000, Requested 9000"),
            Some(7744)
        );
        assert_eq!(super::shrink_output_cap(&mut b, "no numbers"), None);
    }

    #[test]
    fn plain_413_is_not_retried() {
        let (url, _rx) = serve(vec![http(
            "413 Payload Too Large",
            "",
            r#"{"error":"too big"}"#,
        )]);
        let p = lookup("custom", Some(url), None).unwrap();
        let mut c =
            Client::new(p, "m".into(), settings(), None, 3, Duration::from_secs(10)).unwrap();
        let e = c.chat("s", "u").unwrap_err().to_string();
        assert!(e.contains("HTTP 413"), "{e}");
    }

    #[test]
    fn client_errors_are_not_retried() {
        let (url, _rx) = serve(vec![http("401 Unauthorized", "", r#"{"error":"bad key"}"#)]);
        let p = lookup("custom", Some(url), None).unwrap();
        let mut c =
            Client::new(p, "m".into(), settings(), None, 3, Duration::from_secs(10)).unwrap();
        let e = c.chat("s", "u").unwrap_err().to_string();
        assert!(e.contains("HTTP 401"), "{e}");
    }

    #[test]
    fn ollama_native_api() {
        let ok = r#"{"message":{"role":"assistant","content":"hi"},"done_reason":"stop","prompt_eval_count":30,"eval_count":4}"#;
        let (url, rx) = serve(vec![http("200 OK", "", ok)]);
        let p = lookup("ollama", Some(url), None).unwrap();
        let mut c = Client::new(
            p,
            "qwen".into(),
            settings(),
            None,
            0,
            Duration::from_secs(10),
        )
        .unwrap();
        let r = c.chat("s", "u").unwrap();
        assert_eq!(r.content, "hi");
        assert_eq!((r.tokens_in, r.tokens_out), (Some(30), Some(4)));
        let req = rx.recv().unwrap();
        assert!(req.starts_with("POST /api/chat"));
        assert_eq!(body(&req)["options"]["num_ctx"], 8192);
        assert_eq!(body(&req)["stream"], false);
    }
}
