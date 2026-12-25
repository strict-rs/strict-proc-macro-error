### Stop after the first error

Add a validation step to `make_fn` when a name must start with `get_`. Call the helper with `validate_name(&name)?;` before generating the function. `abort!` returns a diagnostic from the helper. The caller's `?` converts it to an `Abort` and preserves the identifier's span. Use `abort_call_site!` when there is no token to blame.

```rust
fn validate_name(name: &syn::Ident) -> Result<(), strict_proc_macro_error::Diagnostic> {
    if !name.to_string().starts_with("get_") {
        strict_proc_macro_error::abort!(name, "expected a name starting with get_");
    }
    Ok(())
}
```

With this check, `make_fn!(get_name);` defines a function and `make_fn!(greet);` points at `greet`. For fallible intermediate values, `ResultExt::expect_or_abort` and `OptionExt::expect_or_abort` attach a message and return a result that the caller can propagate with `?`.
