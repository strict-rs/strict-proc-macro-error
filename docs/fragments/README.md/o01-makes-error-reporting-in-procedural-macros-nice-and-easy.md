# Makes error reporting in procedural macros nice and easy

[![docs.rs](https://docs.rs/proc-macro-error2/badge.svg)](https://docs.rs/proc-macro-error2)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

This crate aims to make error reporting in proc-macros simple and easy to use, and it never panics. A macro returns a fatal error as the `Err` of its `Result` and collects every other error, so one compilation shows all of them at the tokens they belong to.

Also, you can explicitly append a dummy token stream to your errors with `Diagnostics::set_dummy`.

To achieve this, this crate serves as a tiny shim around `proc_macro::Diagnostic` and
`compile_error!`. It detects the most preferable way to emit errors based on compiler's version.
When the underlying diagnostic type is finally stabilized, this crate will be simply
delegating to it, requiring no changes in your code!

So you can just use this crate and have *both* some of `proc_macro::Diagnostic` functionality
available on stable ahead of time and your error-reporting code future-proof.

```toml
[dependencies]
proc-macro-error2 = "2.0"
```

*Supports rustc 1.61 and up*

[Documentation and guide][guide]
