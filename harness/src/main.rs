//! `oxb`: runs AI models on OxideBench tasks and grades their answers.
//!
//! The model's code never runs here: each answer is written to a folder and
//! handed to `oxb-grade`, which builds and tests it in the locked-down
//! container. API keys stay in this process and never reach the container.

mod extract;
mod prompt;
mod provider;
mod run;
mod summary;
mod task;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "oxb",
    version,
    about = "Runs AI models on OxideBench tasks and grades their answers"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Cmd {
    /// Ask a model to solve every task, then grade each answer (Track A: one shot)
    Run {
        /// `<provider>/<model>`, e.g. `groq/openai/gpt-oss-120b` or
        /// `ollama/qwen2.5-coder:7b`. `reference` and `starter` are built-in
        /// self-tests that should score 100% and 0%.
        #[arg(long)]
        model: String,
        /// Task folders, or folders of tasks
        #[arg(long, default_value = "tasks", num_args = 1..)]
        tasks: Vec<PathBuf>,
        /// Only these task ids (comma-separated)
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// Answers per task
        #[arg(long, default_value_t = 1)]
        runs: u32,
        /// Output folder (default: runs/<model row>)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Name shown for this model row (default: `<model> (<provider>)`)
        #[arg(long)]
        label: Option<String>,
        /// Output token cap per answer
        #[arg(long, default_value_t = 16384)]
        max_tokens: u32,
        /// Sampling temperature (default: the provider's)
        #[arg(long)]
        temperature: Option<f64>,
        /// `reasoning_effort` for models that support it (low, medium, high)
        #[arg(long)]
        reasoning_effort: Option<String>,
        /// Ollama only: context window in tokens
        #[arg(long, default_value_t = 32768)]
        num_ctx: u32,
        /// Requests per minute (default: a safe rate for the provider's free tier)
        #[arg(long)]
        rpm: Option<u32>,
        /// Retries for rate limits and server errors
        #[arg(long, default_value_t = 6)]
        retries: u32,
        /// Seconds to wait for one answer
        #[arg(long, default_value_t = 900)]
        timeout: u64,
        /// Override the provider's API URL
        #[arg(long)]
        base_url: Option<String>,
        /// Read the API key from this environment variable instead
        #[arg(long)]
        api_key_env: Option<String>,
        /// Path to oxb-grade
        #[arg(long)]
        grader: Option<PathBuf>,
        /// Where oxb-grade runs the code: docker (recommended) or local
        #[arg(long, default_value = "docker")]
        sandbox: String,
        /// Grader image for --sandbox docker
        #[arg(long, default_value = "oxidebench/grader:dev")]
        image: String,
        /// Write the prompts without calling the model or grading
        #[arg(long)]
        dry_run: bool,
    },
    /// Print the totals for an output folder again
    Summarize {
        /// An output folder from `oxb run`
        out: PathBuf,
    },
    /// List the supported providers and the API key variable each one reads
    Providers,
}

fn main() -> ExitCode {
    match real_main() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn real_main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Run {
            model,
            tasks,
            only,
            runs,
            out,
            label,
            max_tokens,
            temperature,
            reasoning_effort,
            num_ctx,
            rpm,
            retries,
            timeout,
            base_url,
            api_key_env,
            grader,
            sandbox,
            image,
            dry_run,
        } => run::run(run::RunOpts {
            model,
            tasks,
            only,
            runs: runs.max(1),
            out,
            label,
            settings: provider::Settings {
                max_tokens,
                temperature,
                reasoning_effort,
                num_ctx,
            },
            rpm,
            retries,
            timeout: Duration::from_secs(timeout),
            base_url,
            api_key_env,
            grader,
            sandbox,
            image,
            dry_run,
        }),
        Cmd::Summarize { out } => {
            let s = summary::summarize(&out)?;
            print!("{}", summary::render(&s));
            Ok(())
        }
        Cmd::Providers => {
            for p in provider::list() {
                let key = p.key_env.as_deref().unwrap_or("(no key)");
                let rate = p
                    .default_rpm
                    .map_or("no limit".to_string(), |r| format!("{r}/min"));
                println!(
                    "{:<11} {:<20} {:<9} {}\n            {}",
                    p.name, key, rate, p.note, p.base_url
                );
            }
            println!(
                "custom      --base-url <url> [--api-key-env VAR]  any OpenAI-compatible endpoint"
            );
            Ok(())
        }
    }
}
