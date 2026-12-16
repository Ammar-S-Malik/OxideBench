//! The JSON written for every graded run.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::prepare::Prepared;
use crate::task::TaskMeta;

pub const SCHEMA_VERSION: u32 = 1;

/// What the build/test/Miri/Clippy/fmt steps found. Produced wherever the
/// untrusted code runs (inside the container, or locally).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct StepsReport {
    pub toolchain: String,
    pub build: bool,
    pub build_timed_out: bool,
    pub rustc_codes: Vec<String>,
    pub rustc_warnings: u32,
    /// Rendered compiler errors from the build step (solution code only),
    /// truncated. Track B feeds these back to the model.
    pub diagnostics: String,
    pub tests_ran: bool,
    pub tests_passed: u32,
    pub tests_reported: u32,
    pub tests_failed: Vec<String>,
    pub tests_timed_out: bool,
    /// The hidden tests failed to compile against the solution (usually a
    /// changed public API).
    pub tests_compile_error: bool,
    pub tests_expected: u32,
    /// pass, fail, timeout, skipped (build failed) or n/a (task has no unsafe)
    pub miri: String,
    pub clippy_warnings: u32,
    pub clippy_lints: BTreeMap<String, u32>,
    pub fmt_clean: Option<bool>,
    pub durations_secs: BTreeMap<String, f64>,
    /// False if the hidden tests were modified while the solution was built or run.
    pub tests_intact: bool,
}

#[derive(Debug, Serialize)]
pub struct GradeResult {
    pub schema_version: u32,
    pub grader_version: String,
    pub task: String,
    pub category: String,
    pub model_row: Option<String>,
    pub run: Option<u32>,
    pub track: Option<String>,
    /// Built, every hidden test passed, Miri passed where required, and no tampering.
    pub passed: bool,
    pub build: bool,
    pub build_timed_out: bool,
    pub rustc_codes: Vec<String>,
    pub rustc_warnings: u32,
    pub tests_passed: u32,
    pub tests_total: u32,
    pub tests_failed: Vec<String>,
    pub tests_timed_out: bool,
    pub tests_compile_error: bool,
    pub miri: String,
    pub clippy_warnings: u32,
    pub clippy_lints: BTreeMap<String, u32>,
    pub lint_suppressions: u32,
    pub fmt_clean: Option<bool>,
    pub loc: u64,
    pub used_unsafe: bool,
    pub fix_rounds: u32,
    pub tampering: bool,
    pub tampering_reasons: Vec<String>,
    pub disallowed_deps: Vec<String>,
    pub notes: Vec<String>,
    /// Filled in by the harness, not the grader.
    pub tokens_in: Option<u64>,
    pub tokens_out: Option<u64>,
    pub cost_usd: Option<f64>,
    pub stop_reason: Option<String>,
    pub sandbox: String,
    pub toolchain: String,
    pub durations_secs: BTreeMap<String, f64>,
    pub diagnostics: String,
}

pub struct RunIds {
    pub model_row: Option<String>,
    pub run: Option<u32>,
    pub track: Option<String>,
    pub fix_rounds: u32,
}

pub fn assemble(
    meta: &TaskMeta,
    prep: Prepared,
    steps: StepsReport,
    ids: RunIds,
    sandbox: &str,
) -> GradeResult {
    let mut tampering_reasons = prep.tampering;
    if !steps.tests_intact {
        tampering_reasons.push("the hidden tests were modified during the run".into());
    }
    let tests_total = steps.tests_expected.max(steps.tests_reported);
    let tampering = !tampering_reasons.is_empty();
    let miri_ok = steps.miri == "pass" || steps.miri == "n/a";
    let passed = steps.build
        && tests_total > 0
        && steps.tests_passed == tests_total
        && miri_ok
        && !tampering
        && prep.disallowed_deps.is_empty();
    GradeResult {
        schema_version: SCHEMA_VERSION,
        grader_version: env!("CARGO_PKG_VERSION").to_string(),
        task: meta.id.clone(),
        category: meta.category.clone(),
        model_row: ids.model_row,
        run: ids.run,
        track: ids.track,
        passed,
        build: steps.build,
        build_timed_out: steps.build_timed_out,
        rustc_codes: steps.rustc_codes,
        rustc_warnings: steps.rustc_warnings,
        tests_passed: steps.tests_passed,
        tests_total,
        tests_failed: steps.tests_failed,
        tests_timed_out: steps.tests_timed_out,
        tests_compile_error: steps.tests_compile_error,
        miri: steps.miri,
        clippy_warnings: steps.clippy_warnings,
        clippy_lints: steps.clippy_lints,
        lint_suppressions: prep.scan.lint_suppressions,
        fmt_clean: steps.fmt_clean,
        loc: prep.scan.loc,
        used_unsafe: prep.scan.used_unsafe,
        fix_rounds: ids.fix_rounds,
        tampering,
        tampering_reasons,
        disallowed_deps: prep.disallowed_deps,
        notes: prep.notes,
        tokens_in: None,
        tokens_out: None,
        cost_usd: None,
        stop_reason: None,
        sandbox: sandbox.to_string(),
        toolchain: steps.toolchain,
        durations_secs: steps.durations_secs,
        diagnostics: steps.diagnostics,
    }
}
