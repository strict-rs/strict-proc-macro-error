## Add the parser dependency

Reuse the dependencies in the independent `stask/Cargo.toml` when adding a command beside `nightly`. Keep `publish = false` on the runner. Use the same `bpaf` and `template-core` sources as `template-stask` so the parser and handler share types with the runner. Keep `strict-standard` for the command's workspace and process contracts. Use `thiserror` for typed registration errors.

```toml
[dependencies]
bpaf = { version = "0.10.1", registry = "cargo-strict", default-features = false }
strict-standard = { version = "0.5.3", registry = "cargo-strict" }
template-core = { version = "0.17.1", registry = "cargo-strict" }
template-stask = { version = "0.17.1", registry = "cargo-strict" }
thiserror = { version = "2.1.2", registry = "cargo-upgrade" }
```

Keep the upgrade runtime with its exact upgrade derive. Once the strict runtime and a compatible derive are available, select `cargo-strict` for the runtime and let its `~2.1.2` requirement select the derive. Redirect incoming requests for the runtime, remove any same-index redirects, and refresh the runner lock.
