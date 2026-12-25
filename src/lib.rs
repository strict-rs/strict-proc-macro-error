//! # strict-proc-macro-error
//!
//! Error reporting for procedural macros that never panics.
//!
//! A macro describes a problem as a [`Diagnostic`]: a message, the tokens it points at, and
//! optional notes. It then does one of two things with it:
//!
//! - **Abort.** Return the diagnostic as an error and stop. [`abort!`] and [`abort_call_site!`] do
//!   this in one step.
//! - **Emit.** Hand the diagnostic to the [`Diagnostics`] collector and keep going, so that one
//!   compilation reports every problem. [`emit_error!`] and [`emit_call_site_error!`] do this.
//!
//! You **can** mix these usages.
//!
//! The [`macro@proc_macro_error`] attribute creates the collector, runs the macro body and turns
//! its outcome into the tokens the compiler expects.
//!
//! On a stable compiler every error becomes a `compile_error!` invocation. With the `nightly`
//! feature the diagnostics go to the compiler through `proc_macro::Diagnostic`.
//!
//! ```ignore
//! use proc_macro::TokenStream;
//! use strict_proc_macro_error::Abort;
//! use strict_proc_macro_error::Diagnostics;
//! use strict_proc_macro_error::abort;
//! use strict_proc_macro_error::emit_error;
//! use strict_proc_macro_error::proc_macro_error;
//! use syn::DeriveInput;
//!
//! #[proc_macro_derive(Shape)]
//! #[proc_macro_error]
//! pub fn derive_shape(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
//!   // `?` turns a `syn::Error` into an abort.
//!   let input: DeriveInput = syn::parse(input)?;
//!
//!   for field in fields(&input) {
//!     if !is_supported(field) {
//!       // The compiler shows this error, and the loop goes on to find the other fields.
//!       emit_error!(diagnostics, field, "unsupported field type"; help = "use a number type");
//!     }
//!   }
//!   // Stop here if a field was reported.
//!   diagnostics.abort_if_dirty()?;
//!
//!   let Some(sides) = side_count(&input) else {
//!     // The compiler shows this error, and the macro stops.
//!     abort!(input, "a shape needs a `#[sides(...)]` attribute");
//!   };
//!   Ok(generate(&input, sides))
//! }
//! ```
//!
//! ## Cargo features
//!
//! This crate provides *enabled by default* `syn-error` feature that gates the conversions from
//! `syn::Error` into [`Diagnostic`] and [`Abort`]. If you don't use `syn` and want
//! to cut off some of compilation time, you can disable it via
//!
//! ```toml
//! [dependencies]
//! strict-proc-macro-error = { version = "3.0.2", registry = "cargo-strict", default-features = false }
//! ```
//!
//! ***Please note that disabling this feature makes sense only if you don't depend on `syn`
//! directly or indirectly, and you very likely do.**
//!
//! The `nightly` feature reports through `proc_macro::Diagnostic` and needs a nightly compiler.
//!
//! ## Limitations
//!
//! - Warnings are emitted only on nightly, they are ignored on stable.
//! - "help" suggestions can't have their own span info on stable, (essentially inheriting the
//!   parent span).
//! - This crate does not catch panics. If your macro panics, the compiler reports the panic and
//!   none of the collected diagnostics. `panic` is not for error reporting.
//!
//! ## `#[proc_macro_error]` attribute
//!
//! Put the attribute on the function that carries `#[proc_macro]`, `#[proc_macro_derive]` or
//! `#[proc_macro_attribute]`. Give that function one extra trailing parameter of type
//! `&mut Diagnostics` and the return type `Result<TokenStream, Abort>`. The
//! [attribute's documentation](macro@proc_macro_error) describes the rewrite and its settings.
//!
//! Functions that your macro calls are ordinary functions. One that only aborts returns a
//! `Result` whose error is an [`Abort`] or a [`Diagnostic`]. One that emits takes the collector
//! as a parameter.
//!
//! ## Testing
//!
//! Nothing here depends on running inside the compiler. A unit test creates its own collector
//! with [`Diagnostics::new`], passes it to the code under test and inspects what
//! [`Diagnostics::finish`] returns.
//!
//! ## Macros
//!
//! Most of the time you want to use the macros. Syntax is described in the next section below.
//!
//! `abort`, `emit_error` and `emit_warning` take a "source span". This source
//! will be used to highlight the place the error originates from. It must be one of:
//!
//! * *Something* that implements [`ToTokens`] (most types in `syn` and `proc-macro2` do). This
//!   source is the preferable one since it doesn't lose span information on multi-token spans, see
//!   [this issue](https://gitlab.com/CreepySkeleton/proc-macro-error/-/issues/6) for details.
//! * [`proc_macro::Span`]
//! * [`proc-macro2::Span`]
//! * [`SpanRange`]
//!
//! The rest is your message in format-like style.
//!
//! The emitting macros take the [`Diagnostics`] collector before these arguments.
//!
//! - [`abort!`]:
//!
//!   Stop right away and show the error. Expands to `return Err(...)`, an expression of the
//!   [`!`] (never) type.
//!
//! - [`abort_call_site!`]:
//!
//!   Shortcut for `abort!(Span::call_site(), ...)`. Expands to [`!`] (never type).
//!
//! - [`emit_error!`]:
//!
//!   [`proc_macro::Diagnostic`]-like usage - emit the error but keep going,
//!   looking for other errors to report.
//!   The compilation will fail nonetheless. Expands to [`()`] (unit type).
//!
//! - [`emit_call_site_error!`]:
//!
//!   Shortcut for `emit_error!(diagnostics, Span::call_site(), ...)`. Expands to [`()`] (unit
//!   type).
//!
//! - [`emit_warning!`]:
//!
//!   Like `emit_error!` but emit a warning instead of error. The compilation won't fail
//!   because of warnings.
//!   Expands to [`()`] (unit type).
//!
//!   **Beware**: warnings are nightly only, they are completely ignored on stable.
//!
//! - [`emit_call_site_warning!`]:
//!
//!   Shortcut for `emit_warning!(diagnostics, Span::call_site(), ...)`. Expands to [`()`] (unit
//!   type).
//!
//! - [`diagnostic!`]:
//!
//!   Build an instance of `Diagnostic` in format-like style.
//!
//! #### Syntax
//!
//! All the macros have pretty much the same syntax:
//!
//! 1. Shortcut for `return Err(Diagnostic::from(expr).into())`.
//!
//!    ```ignore
//!    abort!(single_expr)
//!    ```
//!
//! 2. The first argument is an expression the span info should be taken from.
//!
//!    The second argument is the error message, it must implement [`ToString`].
//!
//!    ```ignore
//!    abort!(span, message)
//!    ```
//!
//! 3. This form is pretty much the same as 2, except `format!(format_literal, format_args...)` will
//!    be used for the message instead of [`ToString`].
//!
//!    ```ignore
//!    abort!(span, format_literal, format_args...)
//!    ```
//!
//! That's it. `abort!`, `emit_warning`, `emit_error` share this exact syntax, with the collector
//! in front for the emitting ones: `emit_error!(diagnostics, span, message)`.
//!
//! `abort_call_site!`, `emit_call_site_warning`, `emit_call_site_error` lack 1 form
//! and do not take span in 2'th and 3'th forms. Those are essentially shortcuts for
//! `macro!(Span::call_site(), args...)`.
//!
//! `diagnostic!` requires a [`Level`] instance between `span` and second argument
//! (1'th form is the same).
//!
//! > **Important!**
//! >
//! > If you have some type from `proc_macro` or `syn` to point to, do not call `.span()`
//! > on it but rather use it directly:
//! > ```
//! > use strict_proc_macro_error::Abort;
//! > use strict_proc_macro_error::abort;
//! >
//! > fn reject(ty: &syn::Type) -> Result<(), Abort> {
//! > abort!(ty, "BOOM");
//! > //     ^^ <-- avoid .span()
//! > }
//! > ```
//! >
//! > `.span()` calls work too, but you may experience regressions in message quality.
//!
//! #### Note attachments
//!
//! Every macro can have "note" attachments (only 2 and 3 form).
//!
//! ```ignore
//! let opt_help = if have_some_info { Some("did you mean `this`?") } else { None };
//!
//! abort!(
//!     span, message; // <--- attachments start with `;` (semicolon)
//!
//!     help = "format {} {}", "arg1", "arg2"; // <--- every attachment ends with `;`,
//!                                            //      maybe except the last one
//!
//!     note = "to_string"; // <--- one arg uses `.to_string()` instead of `format!()`
//!
//!     yay = "I see what {} did here", "you"; // <--- "help =" and "hint =" are mapped
//!                                            // to Diagnostic::help,
//!                                            // anything else is Diagnostic::note
//!
//!     wow = note_span => "custom span"; // <--- attachments can have their own span
//!                                       //      it takes effect only on nightly though
//!
//!     hint =? opt_help; // <-- "optional" attachment, get displayed only if `Some`
//!                       //     must be single `Option` expression
//!
//!     note =? note_span => opt_help // <-- optional attachments can have custom spans too
//! );
//! ```
//!
//! ## Diagnostic type
//!
//! [`Diagnostic`] type is intentionally designed to resemble [`proc_macro::Diagnostic`]. Not all
//! API is implemented, only the part that can be reasonably implemented on stable.
//! [`Diagnostic::emit`] takes the collector, and [`Diagnostic::abort`] returns the error for the
//! macro body to return.
//!
//! ## Dummy implementations
//!
//! A failed expansion can emit stand-in tokens next to its errors, so that the compiler does not
//! report every use of an item the macro failed to generate. See [`Diagnostics::set_dummy`].
//!
//! [`proc_macro::Span`]: https://doc.rust-lang.org/proc_macro/struct.Span.html
//! [`proc_macro::Diagnostic`]: https://doc.rust-lang.org/proc_macro/struct.Diagnostic.html
//!
//! [`!`]: https://doc.rust-lang.org/std/primitive.never.html
//! [`()`]: https://doc.rust-lang.org/std/primitive.unit.html
//! [`ToString`]: https://doc.rust-lang.org/std/string/trait.ToString.html
//!
//! [`proc-macro2::Span`]: https://docs.rs/proc-macro2/1.0.10/proc_macro2/struct.Span.html
//! [`ToTokens`]: https://docs.rs/quote/1.0.3/quote/trait.ToTokens.html

#![cfg_attr(feature = "nightly", feature(proc_macro_diagnostic))]
#![forbid(unsafe_code)]

extern crate proc_macro;

mod abort;
mod collector;
mod diagnostic;
mod macros;
mod sealed;
mod span_range;

use proc_macro2::TokenStream;
use quote::quote;
pub use strict_proc_macro_error_attr::proc_macro_error;

pub use crate::abort::Abort;
pub use crate::collector::Diagnostics;
pub use crate::diagnostic::Diagnostic;
pub use crate::diagnostic::DiagnosticExt;
pub use crate::diagnostic::Level;
pub use crate::span_range::SpanRange;
pub use crate::span_range::SpanSource;

/// This traits expands `Result<T, Into<Diagnostic>>` with some handy shortcuts.
///
/// Both methods return a `Result` for `?`. They are for error types that convert into a
/// [`Diagnostic`] but not into an [`Abort`].
pub trait ResultExt {
  /// The value of the successful result.
  type Ok;

  /// Behaves like `Result::unwrap` followed by `?`: if self is `Ok` yield the contained value,
  /// otherwise abort the macro with the error.
  ///
  /// # Errors
  ///
  /// Returns the [`Abort`] that carries the converted error.
  fn unwrap_or_abort(self) -> Result<Self::Ok, Abort>;

  /// Behaves like `Result::expect` followed by `?`: if self is `Ok` yield the contained value,
  /// otherwise abort the macro with the error.
  /// If it aborts then resulting error message will be preceded with `message`.
  ///
  /// # Errors
  ///
  /// Returns the [`Abort`] that carries the converted error with `message` in front.
  fn expect_or_abort(self, message: &str) -> Result<Self::Ok, Abort>;
}

/// This traits expands `Option` with some handy shortcuts.
pub trait OptionExt {
  /// The value inside `Some`.
  type Some;

  /// Behaves like `Option::expect` followed by `?`: if self is `Some` yield the contained value,
  /// otherwise abort the macro at the call site with `message`.
  ///
  /// # Errors
  ///
  /// Returns the [`Abort`] that carries `message` when self is `None`.
  fn expect_or_abort(self, message: &str) -> Result<Self::Some, Abort>;
}

impl<Value, Failure: Into<Diagnostic>> ResultExt for Result<Value, Failure> {
  type Ok = Value;

  fn unwrap_or_abort(self) -> Result<Value, Abort> {
    self.map_err(|failure| Abort::from(failure.into()))
  }

  fn expect_or_abort(self, message: &str) -> Result<Value, Abort> {
    self.map_err(|failure| {
      let mut diagnostic = failure.into();
      diagnostic.prefix_message(message);
      Abort::from(diagnostic)
    })
  }
}

impl<Value> OptionExt for Option<Value> {
  type Some = Value;

  fn expect_or_abort(self, message: &str) -> Result<Value, Abort> {
    self.ok_or_else(|| Abort::from(Diagnostic::new(Level::Error, message.to_owned())))
  }
}

/// Runs a macro body and returns the tokens for the compiler.
///
/// The body receives a fresh [`Diagnostics`] collector. Its tokens are returned when it succeeds
/// and no error was emitted. Otherwise the result reports the errors, followed by the dummy
/// tokens if the body set any.
///
/// The [`macro@proc_macro_error`] attribute generates a call to this function. Call it yourself
/// where the attribute does not fit.
///
/// `proc_macro_hack` selects the expression shape that the `proc-macro-hack` crate expects for
/// a failed expansion.
pub fn entry_point<Body>(body: Body, proc_macro_hack: bool) -> proc_macro::TokenStream
where
  Body: FnOnce(&mut Diagnostics) -> Result<proc_macro::TokenStream, Abort>,
{
  let mut diagnostics = Diagnostics::new();
  let outcome = body(&mut diagnostics);
  match diagnostics.finish(outcome) {
    Ok(tokens) => tokens,
    Err(failure) => failure_report(failure, proc_macro_hack).into(),
  }
}

/// Gives a failure report the shape that its call site accepts.
///
/// A macro behind `proc-macro-hack` is called where an expression is expected, so its report
/// goes into a block that also defines the macro `proc-macro-hack` calls. Every other macro
/// returns the report as it is.
#[allow(
  clippy::single_call_fn,
  reason = "the choice of shape is separate from `entry_point` so that a test can check both shapes without a running compiler"
)]
fn failure_report(failure: TokenStream, proc_macro_hack: bool) -> TokenStream {
  if proc_macro_hack {
    quote! {{
        macro_rules! proc_macro_call {
            () => ( unimplemented!() )
        }

        #failure

        unimplemented!()
    }}
  } else {
    failure
  }
}

#[cfg(test)]
mod tests {
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Abort;
  use super::Diagnostic;
  use super::Level;
  use super::OptionExt as _;
  use super::ResultExt as _;
  use super::failure_report;

  /// A value, or the message of the diagnostic that replaced it.
  type Unwrapped = Result<u8, Option<String>>;

  /// A failed comparison between observed and expected conversions.
  type UnwrappedFailure<const COUNT: usize> = ComparisonFailure<[Unwrapped; COUNT], [Unwrapped; COUNT]>;

  /// A result whose error is a diagnostic with `message`.
  fn failed(message: &str) -> Result<u8, Diagnostic> {
    Err(Diagnostic::new(Level::Error, message.to_owned()))
  }

  /// The value of `outcome`, or the message of the diagnostic it aborted with.
  fn unwrapped(outcome: Result<u8, Abort>) -> Unwrapped {
    outcome.map_err(|abort| abort.diagnostic().map(|diagnostic| diagnostic.message().to_owned()))
  }

  #[test]
  fn successful_result_keeps_its_value() -> Result<(), UnwrappedFailure<2>> {
    let success: Result<u8, Diagnostic> = Ok(7);
    let expected: Result<u8, Diagnostic> = Ok(9);
    ensure_eq(
      [
        unwrapped(success.unwrap_or_abort()),
        unwrapped(expected.expect_or_abort("context")),
      ],
      [Ok(7), Ok(9)],
      "a successful result must pass through both shortcuts unchanged",
    )
    .map(drop)
  }

  #[test]
  fn failed_result_aborts_with_its_error() -> Result<(), UnwrappedFailure<2>> {
    ensure_eq(
      [
        unwrapped(failed("missing field").unwrap_or_abort()),
        unwrapped(failed("missing field").expect_or_abort("while reading the struct")),
      ],
      [
        Err(Some("missing field".to_owned())),
        Err(Some("while reading the struct: missing field".to_owned())),
      ],
      "a failed result must abort with its own message, and `expect_or_abort` must put its context in front",
    )
    .map(drop)
  }

  #[test]
  fn option_aborts_with_the_given_message_only_when_empty() -> Result<(), UnwrappedFailure<2>> {
    ensure_eq(
      [
        unwrapped(Some(3_u8).expect_or_abort("expected a value")),
        unwrapped(None::<u8>.expect_or_abort("expected a value")),
      ],
      [Ok(3), Err(Some("expected a value".to_owned()))],
      "a present value must pass through, and an absent one must abort with the message",
    )
    .map(drop)
  }

  #[test]
  fn plain_failure_report_is_returned_unchanged() -> Result<(), ComparisonFailure<String, String>> {
    ensure_eq(
      failure_report(quote!(compile_error! { "problem" }), false).to_string(),
      quote!(compile_error! { "problem" }).to_string(),
      "a macro that is called as an item or statement must return its report as it is",
    )
    .map(drop)
  }

  #[test]
  fn hack_failure_report_is_a_block_that_defines_the_call_macro() -> Result<(), ComparisonFailure<String, String>> {
    ensure_eq(
      failure_report(quote!(compile_error! { "problem" }), true).to_string(),
      quote! {{
          macro_rules! proc_macro_call {
              () => ( unimplemented!() )
          }

          compile_error! { "problem" }

          unimplemented!()
      }}
      .to_string(),
      "the report must sit in one block after the macro that proc-macro-hack calls",
    )
    .map(drop)
  }
}
