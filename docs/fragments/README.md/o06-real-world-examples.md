## Check the expansion

The checkout's private `test-crate/lib.rs` macros exercise the collector inside the compiler. Compare the expansion of `ok!` in [the success case](tests/ok.rs) with the failures in [the diagnostic cases](tests/macro-errors.rs).

```text
input → #[proc_macro_error] → body with a fresh Diagnostics
                                  ├── success with no errors → generated tokens
                                  └── errors or abort → diagnostics and any dummy tokens
```

Run `just test-all` to check stable output against `tests/ui`. Run `just x nightly` to exercise the compiler backend against `tests/ui-nightly`. A unit test outside a compiler expansion uses stored diagnostics even with the `nightly` feature enabled.
