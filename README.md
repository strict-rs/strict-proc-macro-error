<!-- Do not edit; generated file. -->

# `strict-proc-macro-error`

[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

Report invalid input at the tokens a user needs to change. The `#[proc_macro_error]` attribute gives each macro expansion its own `Diagnostics` collector. Return an `Abort` to stop immediately, or collect several errors and report them together.

Use Rust `1.100` or newer. Configure the `cargo-strict` and `cargo-upgrade` registries, then add these entries to the procedural macro crate. Keep the syntax and token providers on the same registry as the runtime's own dependencies so the conversions and spans share their Rust types.

```toml
[lib]
proc-macro = true

[dependencies]
strict-proc-macro-error = { version = "3.0.2", registry = "cargo-strict" }
quote = { version = "1.0.50", registry = "cargo-upgrade" }
syn = { version = "3.0.13", registry = "cargo-upgrade", features = ["full"] }
```

The runtime reexports the matching attribute. Import both from `strict_proc_macro_error`. Run `cargo doc --open -p strict-proc-macro-error` in the checkout to read the [macro guide][guide].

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

## Examples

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

## Check the expansion

The checkout's private `test-crate/lib.rs` macros exercise the collector inside the compiler. Compare the expansion of `ok!` in [the success case](tests/ok.rs) with the failures in [the diagnostic cases](tests/macro-errors.rs).

```text
input → #[proc_macro_error] → body with a fresh Diagnostics
                                  ├── success with no errors → generated tokens
                                  └── errors or abort → diagnostics and any dummy tokens
```

Run `just test-all` to check stable output against `tests/ui`. Run `just x nightly` to exercise the compiler backend against `tests/ui-nightly`. A unit test outside a compiler expansion uses stored diagnostics even with the `nightly` feature enabled.

## Limitations

| Configuration | Errors | Warnings and help |
|---|---|---|
| Default, including on a nightly compiler | Emit `compile_error!` tokens. | Ignore warnings and use the parent diagnostic's span for help. |
| `nightly` feature on a nightly compiler | Report through `proc_macro::Diagnostic` during expansion. | Emit warnings and preserve separate help spans. |

Use `Diagnostics::set_dummy` to supply replacement tokens when an expansion fails. Use `append_dummy` to extend them. If a macro panics, the compiler reports the panic and the collector cannot finish.

## MSRV policy

The minimum supported Rust version is `1.100`. A deliberate increase is a breaking change. A compatible update to an existing dependency can also raise the minimum. Verify the default features with `cargo +1.100.0 check --workspace` and exercise the compiler diagnostic backend separately with `just x nightly`.

## Motivation

An invalid token and an invalid declaration need different spans. [`abort!`] can underline a sequence of tokens, while [`abort_call_site!`] points at the invocation. Converting a combined `syn::Error` preserves the first message and its range, then attaches each subsequent message to its own range.

The collector renders [`compile_error!`][compl_err] on stable and supports [`proc_macro::Diagnostic`][] with the nightly feature. Keeping the collector local to one expansion also lets a test inspect `Diagnostics::finish` without running a compiler plugin. See the [macro guide][guide] for the complete syntax.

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

[`abort_call_site!`]: src/macros.rs
[`abort!`]: src/macros.rs
[guide]: src/lib.rs
