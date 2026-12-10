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
