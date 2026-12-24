## MSRV policy

The minimum supported Rust version is `1.100` for the runtime, attribute macro, and test crate. Raising this minimum is a breaking change.

However, if an existing dependency requires a higher MSRV without a semver breaking update, this may be raised.
