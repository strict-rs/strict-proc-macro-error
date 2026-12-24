# Makes error reporting in procedural macros nice and easy

[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

This crate aims to make error reporting in proc-macros simple and easy to use.
Migrate from `panic!`-based errors for as little effort as possible!

Also, you can explicitly [append a dummy token stream][crate::dummy] to your errors.

On stable Rust, the macro emits `compile_error!` tokens. Enable the `nightly` feature on a nightly compiler to use `proc_macro::Diagnostic` and emit warnings.

```toml
[dependencies]
strict-proc-macro-error = { version = "1.0.1", registry = "cargo-upgrade" }
```

*Requires Rust `1.100` or newer.*

Run `cargo doc --open -p strict-proc-macro-error` in the checkout to read the [macro guide][guide] for this release.
