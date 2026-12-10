<!-- Do not edit; generated file. -->

# Makes error reporting in procedural macros nice and easy

[![docs.rs](https://docs.rs/proc-macro-error2/badge.svg)](https://docs.rs/proc-macro-error2)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

This crate aims to make error reporting in proc-macros simple and easy to use, and it never panics. A macro returns a fatal error as the `Err` of its `Result` and collects every other error, so one compilation shows all of them at the tokens they belong to.

Also, you can explicitly append a dummy token stream to your errors with `Diagnostics::set_dummy`.

To achieve this, this crate serves as a tiny shim around `proc_macro::Diagnostic` and
`compile_error!`. It detects the most preferable way to emit errors based on compiler's version.
When the underlying diagnostic type is finally stabilized, this crate will be simply
delegating to it, requiring no changes in your code!

So you can just use this crate and have *both* some of `proc_macro::Diagnostic` functionality
available on stable ahead of time and your error-reporting code future-proof.

```toml
[dependencies]
proc-macro-error2 = "2.0"
```

*Supports rustc 1.61 and up*

[Documentation and guide][guide]

## Quick example

Code:

```rust
#[proc_macro]
#[proc_macro_error]
pub fn make_fn(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
    let mut input = TokenStream2::from(input).into_iter();
    let name = input.next().expect_or_abort("expected a function name")?;
    if let Some(second) = input.next() {
        abort! { second,
            "I don't like this part!";
                note = "I see what you did there...";
                help = "I need only one part, you know?";
        }
    }

    Ok(quote!( fn #name() {} ).into())
}
```

This is how the error is rendered in a terminal:

<p align="center">
<img src="https://user-images.githubusercontent.com/50968528/78830016-d3b46a80-79d6-11ea-9de2-972e8d7904ef.png" width="600">
</p>

And this is what your users will see in their IDE:

<p align="center">
<img src="https://user-images.githubusercontent.com/50968528/78830547-a9af7800-79d7-11ea-822e-59e29bda335c.png" width="600">
</p>

## Examples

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

## Real world examples

* [`structopt-derive`](https://github.com/TeXitoi/structopt/tree/master/structopt-derive)
  (abort-like usage)
* [`auto-impl`](https://github.com/auto-impl-rs/auto_impl/) (emit-like usage)

## Limitations

- Warnings are emitted only on nightly, they are ignored on stable.
- "help" suggestions can't have their own span info on stable,
  (essentially inheriting the parent span).
- If your macro happens to trigger a panic, no errors will be displayed. This is not a
  technical limitation but rather intentional design. `panic` is not for error reporting.

## MSRV policy

The MSRV is currently `1.61`, and this is considered a breaking change to increase.

However, if an existing dependency requires a higher MSRV without a semver breaking update, this may be raised.

## Motivation

A procedural macro has few ways to report an error, and each one falls short on its own:

- It can panic. A panic carries no span, so `rustc` highlights the whole invocation and not the token that is wrong. A panic also hides every other error the macro could have reported. Panics are for bugs, not for input the user got wrong.

- It can return a `syn::Error` that becomes a [`compile_error!`][compl_err] invocation. That keeps the span. Notes and help lines, warnings, and stand-in tokens for a failed expansion are left to every macro author.

- There is [`proc_macro::Diagnostic`][], which has notes, help and warnings, but it is still experimental.

This crate keeps the `Result`-based flow and adds what is missing from it:

- Its `Diagnostic` resembles [`proc_macro::Diagnostic`][] and works on stable. The `nightly` feature hands every diagnostic to the compiler directly.
- A fatal error is returned with [`abort!`]/[`abort_call_site!`]. Every other error is collected, so one compilation reports all of them.
- A diagnostic can point at a whole sequence of tokens on stable.
- A failed expansion can emit a dummy implementation, so that one mistake is not reported a second time wherever the missing item is used.

See [the Guide][guide].

## Disclaimer
Please note that **this crate is not intended to be used in any way other
than error reporting in procedural macros**, use `Result` and `?` (possibly along with one of the
many helpers out there) for anything else.

<br>

#### License

<sup>
Licensed under either of <a href="LICENSE-APACHE">Apache License, Version
2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
</sub>


[compl_err]: https://doc.rust-lang.org/std/macro.compile_error.html
[`proc_macro::Diagnostic`]: https://doc.rust-lang.org/proc_macro/struct.Diagnostic.html

[crate::dummy]: https://docs.rs/proc-macro-error2/1/proc_macro_error/dummy/index.html
[crate::multi]: https://docs.rs/proc-macro-error2/1/proc_macro_error/multi/index.html

[`abort_call_site!`]: https://docs.rs/proc-macro-error2/1/proc_macro_error/macro.abort_call_site.html
[`abort!`]: https://docs.rs/proc-macro-error2/1/proc_macro_error/macro.abort.html
[guide]: https://docs.rs/proc-macro-error2
