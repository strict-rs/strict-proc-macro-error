## Quick example

Put this function in the macro crate's `src/lib.rs`. The attribute turns the extra collector parameter and the fallible return type into a compiler-facing entry point.

```rust
use proc_macro::TokenStream;
use quote::quote;
use strict_proc_macro_error::{Abort, Diagnostics, proc_macro_error};

#[proc_macro]
#[proc_macro_error]
pub fn make_fn(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
    let name: syn::Ident = syn::parse(input)?;
    Ok(quote!(fn #name() -> &'static str { stringify!(#name) }).into())
}
```

In a consumer that imports the macro, `make_fn!(greet);` defines a function that returns `"greet"`. With `make_fn!(greet twice);`, the parser rejects the extra token. The default `syn-error` feature lets `?` turn that error into an `Abort` at the offending span.
