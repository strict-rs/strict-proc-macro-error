## The `nightly` Feature

- `strict-proc-macro-error/nightly` enables `proc_macro_diagnostic`, which compiles only on a nightly toolchain. It also enables `test-crate/nightly`, which builds the fixture macros against the same backend. The `stable` feature profile in `template.config.toml` excludes both features from the standard gates.
- Run `just x nightly` after changing `src/collector/delegate.rs` or anything else that feature reaches. It runs Clippy and the tests with every feature on the nightly toolchain.
