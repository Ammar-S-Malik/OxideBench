//! A request builder whose type tracks which parts have been set, so that
//! `build` only exists once a method and a URL are chosen, and `body` only
//! for methods that carry one.

use std::fmt;

/// An HTTP method, as a type.
pub trait Method {
    const NAME: &'static str;
}

/// Methods that may carry a body.
pub trait BodyMethod: Method {}

pub struct Get;
pub struct Post;
pub struct Put;
pub struct Delete;

impl Method for Get {
    const NAME: &'static str = "GET";
}
impl Method for Post {
    const NAME: &'static str = "POST";
}
impl Method for Put {
    const NAME: &'static str = "PUT";
}
impl Method for Delete {
    const NAME: &'static str = "DELETE";
}
impl BodyMethod for Post {}
impl BodyMethod for Put {}

/// No method chosen yet.
pub struct NoMethod;
/// No URL given yet.
pub struct NoUrl;

/// A parsed `http://` or `https://` URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub https: bool,
    /// Host, with `:port` if one was given.
    pub host: String,
    /// Starts with `/`; `/` if the URL had no path.
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: &'static str,
    pub url: Url,
    /// `path` plus any query string.
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// Builds a `Request`. `M` is `NoMethod` or a `Method` type; `U` is `NoUrl`
/// or `Url`.
pub struct Builder<M, U> {
    method: M,
    url: U,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

impl Url {
    /// Parses `http[s]://host[:port][/path]`. The host must be non-empty and
    /// contain no spaces.
    ///
    /// # Errors
    /// A short reason.
    pub fn parse(s: &str) -> Result<Url, String> {
        let (https, rest) = if let Some(r) = s.strip_prefix("https://") {
            (true, r)
        } else if let Some(r) = s.strip_prefix("http://") {
            (false, r)
        } else {
            return Err(format!("unsupported scheme in {s:?}"));
        };
        let (host, path) = rest.find('/').map_or((rest, "/"), |i| rest.split_at(i));
        if host.is_empty() || host.contains(' ') {
            return Err(format!("bad host in {s:?}"));
        }
        Ok(Url {
            https,
            host: host.to_string(),
            path: path.to_string(),
        })
    }
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            ' ' => out.push_str("%20"),
            '&' => out.push_str("%26"),
            '=' => out.push_str("%3D"),
            '%' => out.push_str("%25"),
            c => out.push(c),
        }
    }
    out
}

impl Default for Builder<NoMethod, NoUrl> {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder<NoMethod, NoUrl> {
    #[must_use]
    pub fn new() -> Self {
        Builder {
            method: NoMethod,
            url: NoUrl,
            query: Vec::new(),
            headers: Vec::new(),
            body: None,
        }
    }
}

impl<M, U> Builder<M, U> {
    fn with_method<N>(self, method: N) -> Builder<N, U> {
        Builder {
            method,
            url: self.url,
            query: self.query,
            headers: self.headers,
            body: self.body,
        }
    }

    /// Adds a header; repeated names are kept in order.
    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    /// Adds a query parameter. Keys and values are percent-encoded: space,
    /// `&`, `=` and `%`.
    #[must_use]
    pub fn query(mut self, key: &str, value: &str) -> Self {
        self.query.push((encode(key), encode(value)));
        self
    }
}

impl<U> Builder<NoMethod, U> {
    #[must_use]
    pub fn get(self) -> Builder<Get, U> {
        self.with_method(Get)
    }

    #[must_use]
    pub fn post(self) -> Builder<Post, U> {
        self.with_method(Post)
    }

    #[must_use]
    pub fn put(self) -> Builder<Put, U> {
        self.with_method(Put)
    }

    #[must_use]
    pub fn delete(self) -> Builder<Delete, U> {
        self.with_method(Delete)
    }
}

impl<M> Builder<M, NoUrl> {
    /// # Errors
    /// The URL doesn't parse.
    pub fn url(self, url: &str) -> Result<Builder<M, Url>, String> {
        let url = Url::parse(url)?;
        Ok(Builder {
            method: self.method,
            url,
            query: self.query,
            headers: self.headers,
            body: self.body,
        })
    }
}

impl<M: BodyMethod, U> Builder<M, U> {
    /// Sets the body, replacing any earlier one.
    #[must_use]
    pub fn body(mut self, body: &str) -> Self {
        self.body = Some(body.to_string());
        self
    }
}

impl<M: Method> Builder<M, Url> {
    #[must_use]
    pub fn build(self) -> Request {
        let mut target = self.url.path.clone();
        for (i, (k, v)) in self.query.iter().enumerate() {
            target.push(if i == 0 { '?' } else { '&' });
            target.push_str(&format!("{k}={v}"));
        }
        Request {
            method: M::NAME,
            url: self.url,
            target,
            headers: self.headers,
            body: self.body,
        }
    }
}

impl fmt::Display for Request {
    /// HTTP/1.1 text: the request line, `Host`, the headers in order,
    /// `Content-Length` if there is a body, a blank line, then the body.
    /// Lines end with `\r\n`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} HTTP/1.1\r\nHost: {}\r\n",
            self.method, self.target, self.url.host
        )?;
        for (k, v) in &self.headers {
            write!(f, "{k}: {v}\r\n")?;
        }
        if let Some(body) = &self.body {
            write!(f, "Content-Length: {}\r\n\r\n{body}", body.len())
        } else {
            f.write_str("\r\n")
        }
    }
}
