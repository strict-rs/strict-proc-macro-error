## The Compiler-Output Test

- `tests/macro-errors.rs` compiles fixtures and compares the compiler's output with the adjacent `.stderr` file. The `nightly` feature selects which fixtures it uses.
- Without `nightly` it uses `tests/ui`, whose recorded output is the `compile_error!` rendering. It runs in `just test-all` on stable and in the coverage gates on nightly, so every fixture there must render the same on both compilers.
- With `nightly` it uses `tests/ui-nightly`, whose recorded output is what the nightly backend reports through the compiler. `just x nightly` and the per-feature coverage gate run it. It is the only test that runs `src/collector/delegate.rs` inside a compiler.
- The macros in `test-crate` run only inside the compiler. This test is the only place where coverage sees them, and where it sees the code paths of the library that need a real compiler span.
- Refresh the recorded output with `TRYBUILD=overwrite just test` for `tests/ui` and `TRYBUILD=overwrite just x nightly` for `tests/ui-nightly`, then review the `.stderr` changes with `git diff`.
