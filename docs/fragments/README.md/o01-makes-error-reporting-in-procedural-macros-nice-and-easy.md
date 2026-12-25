# `strict-proc-macro-error`

[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

Report invalid input at the tokens a user needs to change. The `#[proc_macro_error]` attribute gives each macro expansion its own `Diagnostics` collector. Return an `Abort` to stop immediately, or collect several errors and report them together.

Use Rust `1.100` or newer. Configure the `cargo-strict` and `cargo-upgrade` registries, then add these entries to the procedural macro crate. Keep the syntax and token providers on the same registry as the runtime's own dependencies so the conversions and spans share their Rust types.

```toml
[lib]
proc-macro = true

[dependencies]
strict-proc-macro-error = { version = "3.0.2", registry = "cargo-strict" }
quote = { version = "1.0.50", registry = "cargo-upgrade" }
syn = { version = "3.0.13", registry = "cargo-upgrade", features = ["full"] }
```

The runtime reexports the matching attribute. Import both from `strict_proc_macro_error`. Run `cargo doc --open -p strict-proc-macro-error` in the checkout to read the [macro guide][guide].
