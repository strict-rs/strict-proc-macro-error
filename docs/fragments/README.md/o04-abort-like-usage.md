### Abort-like usage

```rust
use strict_proc_macro_error::{
    proc_macro_error,
    abort,
    abort_call_site,
    Abort,
    Diagnostics,
    ResultExt,
    OptionExt,
};
use proc_macro::TokenStream;
use syn::DeriveInput;
use quote::quote;

// This is your main entry point
#[proc_macro]
// This attribute *MUST* be placed on top of the #[proc_macro] function
#[proc_macro_error]
pub fn make_answer(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
    // `?` turns a `syn::Error` into an abort
    let input: DeriveInput = syn::parse(input)?;

    if let Err(err) = some_logic(&input) {
        // we've got a span to blame, let's use it
        // This immediately returns from the proc-macro and shows the error
        //
        // You can use `proc_macro::Span`, `proc_macro2::Span`, and
        // anything that implements `quote::ToTokens` (almost every type from
        // `syn` and `proc_macro2`)
        abort!(err, "You made an error, go fix it: {}", err.msg);
    }

    // `Result` has some handy shortcuts if your error type implements
    // `Into<Diagnostic>`. `Option` has one unconditionally.
    more_logic(&input).expect_or_abort("What a careless user, behave!")?;

    if !more_logic_for_logic_god(&input) {
        // We don't have an exact location this time,
        // so just highlight the proc-macro invocation itself
        abort_call_site!(
            "Bad, bad user! Now go stand in the corner and think about what you did!");
    }

    // Now all the processing is done, return `proc_macro::TokenStream`
    Ok(quote!(/* stuff */).into())
}
```
