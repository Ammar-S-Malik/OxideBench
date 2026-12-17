# A declarative macro that generates an argument parser

Write the `cli_args!` macro in `src/lib.rs` (a `macro_rules!` macro,
exported with `#[macro_export]`; no procedural macros, no extra crates, no
`unsafe`). Keep `ArgError` as it is; you may add `#[doc(hidden)]` helper
items to the crate. Usage looks like this:

```rust
cli_args! {
    /// Any attributes, including derives, are kept on the struct.
    #[derive(Debug)]
    pub struct Opts {
        #[short = 'v']
        verbose: bool,                          // a flag
        #[short = 'n']
        name: String = String::from("world"),   // an option with a default
        count: u32,                             // a required option
        tags: Vec<String>,                      // repeatable
        max_width: Option<u16>,                 // optional
    }
}
```

The macro emits the struct (with any visibility, every field `pub`, the
same types) and an `impl` with:

- `pub fn parse<I, S>(args: I) -> Result<Self, ArgError>` where
  `I: IntoIterator<Item = S>, S: AsRef<str>` (arguments without the program
  name). Each field `foo_bar` is set by `--foo-bar` (underscores become
  dashes; `--foo_bar` is unknown), or by `-x` if it has `#[short = 'x']`.
  A `bool` field is a flag set to `true` by its name, and is `false`
  otherwise; `--flag=value` is `BadValue`. Every other field takes a value:
  `--name=value`, or the next argument whatever it looks like (so `-1.5` can
  be a value); `--name` at the end is `MissingValue` with the flag as
  written. Values are parsed with `FromStr` (`BadValue { flag, value }` on
  failure, with the flag as written before any `=`). If an option is given
  twice, the last value wins, except `Vec<T>`, which collects every value
  in order. `Option<T>` is `None` when not given; `T = expr` uses the
  default; a plain `T` is required (`MissingRequired("field_name")`).
  `--help` or `-h` anywhere returns `Help(help text)`. Any other argument
  starting with `-` is `UnknownFlag` (as written, including any `=value`);
  one that doesn't is `Positional`. Errors are reported for the first
  problem, left to right; a missing required option is reported after all
  arguments were read.
- `pub fn help() -> String`: `Usage: <StructName> [OPTIONS]`, then
  `Options:`, then one line per field in order, each ending in `\n`: two
  spaces, then `-x, ` if it has a short name, then `--long-name`, then
  nothing for a flag, ` <Type>...` for `Vec<Type>`, ` <Type> (required)` for
  a required option, and ` <Type>` otherwise (the inner type for `Option`).
  `<Type>` is the type exactly as written, e.g. `<u32>`.

The trailing comma after the last field is optional, and a struct may have
no fields at all.
