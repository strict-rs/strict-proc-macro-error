### `proc_macro::Diagnostic`-like usage

```rust
use strict_proc_macro_error::*;
use proc_macro::TokenStream;
use syn::{Attribute, Fields, ItemStruct};
use quote::quote;

fn process_attrs(attrs: &[Attribute], diagnostics: &mut Diagnostics) -> Vec<Attribute> {
    attrs
        .iter()
        .filter_map(|attr| match process_attr(attr) {
            Ok(res) => Some(res),
            Err(msg) => {
                emit_error!(diagnostics, attr, "Invalid attribute: {}", msg);
                None
            }
        })
        .collect()
}

fn process_fields(_fields: &Fields, _diagnostics: &mut Diagnostics) -> Vec<TokenStream> {
    // processing fields in pretty much the same way as attributes
    Vec::new()
}

#[proc_macro]
#[proc_macro_error]
pub fn make_answer(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
    let input: ItemStruct = syn::parse(input)?;
    let attrs = process_attrs(&input.attrs, diagnostics);

    // abort right now if some errors were encountered
    // at the attributes processing stage
    diagnostics.abort_if_dirty()?;

    let fields = process_fields(&input.fields, diagnostics);

    // no need to think about emitted errors
    // #[proc_macro_error] will handle them for you
    //
    // just return a TokenStream as you normally would
    Ok(quote!(/* stuff */).into())
}
```
