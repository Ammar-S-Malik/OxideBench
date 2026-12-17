# Replace hand-rolled globals with `LazyLock` and `OnceLock`

`src/lib.rs` keeps process-wide state in `static mut` variables guarded by
`Once` and `unsafe`, written before Rust 1.80. The crate is on edition 2024,
where it no longer compiles. Rewrite the global state with the standard
library's thread-safe types and no `unsafe` at all:

- `pub static UNITS: LazyLock<HashMap<&'static str, f64>>`: the unit table
  (metres per unit), built on first use.
- `pub static CONFIG: OnceLock<Config>`: the configuration, set at most once.
- `pub static CALLS: AtomicU64`: how many times `convert` has been called.

Keep every existing public function, its signature and its behaviour,
including from several threads at once: `set_config` succeeds only the first
time and otherwise gives its argument back, `config()` returns a `'static`
reference, and every call to `convert` from any thread is counted. Keep
`edition = "2024"`, and don't add attributes that switch lints off.
Standard library only, no extra crates.
