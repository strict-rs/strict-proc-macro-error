## Add the parser dependency

Reuse the dependencies in the independent `stask/Cargo.toml` when adding a command beside `nightly`. Keep `publish = false` on the runner. Use the same `bpaf` and `template-core` sources as `template-stask` so the parser and handler share types with the runner. Keep `strict-standard` for the command's workspace and process contracts. Use `thiserror` for typed registration errors.

```toml
[dependencies]
bpaf = { version = "0.10.2", registry = "cargo-strict", default-features = false }
strict-standard = { version = "0.5.4", registry = "cargo-strict" }
template-core = { version = "0.17.2", registry = "cargo-strict" }
template-stask = { version = "0.17.2", registry = "cargo-strict" }
thiserror = { version = "2.1.2", registry = "cargo-strict" }
```

Let the strict runtime select its compatible derive on the same index. Patch incoming requests for the runtime at their original sources. Refresh the runner lock and inspect the selected package IDs.
