### Collect several errors

To report all invalid names in one expansion, parse a list and pass the collector to `emit_error!`. The following macro uses the same imports as `make_fn` and the same `validate_name` helper.

```rust
#[proc_macro]
#[proc_macro_error]
pub fn make_getters(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
    use syn::parse::Parser as _;
    use syn::punctuated::Punctuated;

    let names = Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated.parse(input)?;
    for name in &names {
        if let Err(error) = validate_name(name) {
            strict_proc_macro_error::emit_error!(diagnostics, error);
        }
    }
    diagnostics.abort_if_dirty()?;
    let names = names.iter();
    Ok(quote!(#(fn #names() -> &'static str { stringify!(#names) })*).into())
}
```

`make_getters!(greet, get_name, farewell);` reports both invalid identifiers. The collector stops code generation after the loop. A separate invocation with valid names receives a fresh collector.
