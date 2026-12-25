## MSRV policy

The minimum supported Rust version is `1.100`. A deliberate increase is a breaking change. A compatible update to an existing dependency can also raise the minimum. Verify the default features with `cargo +1.100.0 check --workspace` and exercise the compiler diagnostic backend separately with `just x nightly`.
