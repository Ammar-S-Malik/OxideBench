# A `json!` macro

`src/lib.rs` defines a JSON `Value` type with `From` conversions and a
`Display` impl. Replace the placeholder `json!` macro with a real
`macro_rules!` macro, exported with `#[macro_export]`, that builds a `Value`
from JSON-like syntax. No external crates, no proc macros, no `unsafe`. Don't
change `Value`, its `From` impls or its `Display` impl.

```rust
let name = "ana";
let v = json!({
    "name": name,
    "age": 30 + 1,
    "tags": ["a", "b", null],
    "admin": false,
    "address": { "city": "Porto", "zip": null },
    "scores": [1.5, -2, { "nested": [] }],
});
```

- `null`, `true` and `false` become `Value::Null` and `Value::Bool`.
- `[ ... ]` becomes `Value::Array` and `{ ... }` becomes `Value::Object`,
  nested to any depth. Empty `[]` and `{}` work. A trailing comma is allowed
  in both.
- Object keys are string literals, followed by `:`. Entries keep their order.
- Any other value is a Rust expression, converted with `Value::from`. It may
  be more than one token (`30 + 1`, `-2`, `name.len()`, `x.clone()`), as long
  as it has no top-level commas.
- `json!` works from other crates, without them importing anything else.
