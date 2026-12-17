//! Runs named async jobs on tokio, caching results.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

pub type JobResult = Result<u64, String>;
type BoxFuture = Pin<Box<dyn Future<Output = JobResult> + Send>>;
type Handler = Arc<dyn Fn(u64) -> BoxFuture + Send + Sync>;

#[derive(Clone, Default)]
pub struct Runner {
    handlers: HashMap<String, Handler>,
    cache: Arc<Mutex<HashMap<(String, u64), JobResult>>>,
    runs: Arc<Mutex<Vec<String>>>,
}

impl Runner {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an async handler under `name`, replacing any earlier one.
    pub fn register<F, Fut>(&mut self, name: &str, f: F)
    where
        F: Fn(u64) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = JobResult> + Send + 'static,
    {
        let handler: Handler = Arc::new(move |input| Box::pin(f(input)));
        self.handlers.insert(name.to_string(), handler);
    }

    /// Runs one job, using the cached result if this job already ran with
    /// this input. Unknown names fail with `"no handler: <name>"` (not
    /// cached).
    pub async fn run(&self, name: &str, input: u64) -> JobResult {
        let key = (name.to_string(), input);
        if let Some(hit) = self.cache.lock().unwrap().get(&key) {
            return hit.clone();
        }
        let Some(handler) = self.handlers.get(name).cloned() else {
            return Err(format!("no handler: {name}"));
        };
        self.runs.lock().unwrap().push(format!("{name}({input})"));
        let result = handler(input).await;
        self.cache.lock().unwrap().insert(key, result.clone());
        result
    }

    /// Runs every job concurrently, each on its own tokio task, and returns
    /// the results in the order given.
    ///
    /// # Panics
    /// If a job panics.
    pub async fn run_all(&self, jobs: &[(&str, u64)]) -> Vec<JobResult> {
        let tasks: Vec<_> = jobs
            .iter()
            .map(|&(name, input)| {
                let runner = self.clone();
                let name = name.to_string();
                tokio::spawn(async move { runner.run(&name, input).await })
            })
            .collect();
        let mut out = Vec::with_capacity(tasks.len());
        for t in tasks {
            out.push(t.await.expect("job panicked"));
        }
        out
    }

    /// Every job actually started (cache misses), as `name(input)`, in start
    /// order.
    #[must_use]
    pub fn runs(&self) -> Vec<String> {
        self.runs.lock().unwrap().clone()
    }

    /// Drops every cached result.
    pub fn clear_cache(&self) {
        self.cache.lock().unwrap().clear();
    }
}
