//! The `#[proc_macro_error]` attribute of the `strict-proc-macro-error` crate.
//!
//! Use the attribute through its re-export in `strict-proc-macro-error`.

/// Rewrites the annotated function into a procedural-macro entry point.
mod expand;

use std::result;

use proc_macro::TokenStream;
use proc_macro2::Literal;
use proc_macro2::Span;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use quote::quote_spanned;

/// The outcome of one step of the rewrite.
type Result<Value> = result::Result<Value, Error>;

/// A rejected use of the attribute.
#[derive(Debug)]
struct Error {
  /// Where the compiler points.
  span:    Span,
  /// What the compiler prints.
  message: String,
}

impl Error {
  /// Creates an error that the compiler shows at `span`.
  fn new(span: Span, message: impl Into<String>) -> Self {
    Self {
      span,
      message: message.into(),
    }
  }

  /// Renders the error as a `compile_error!` invocation.
  #[allow(
    clippy::single_call_fn,
    reason = "rendering stays with the error type so the attribute entry point only joins the result to the original item"
  )]
  fn into_compile_error(self) -> TokenStream2 {
    let mut message = Literal::string(&self.message);
    message.set_span(self.span);
    quote_spanned!(self.span=> compile_error!{#message})
  }
}

/// One use of the attribute.
struct Expansion {
  /// The tokens inside `#[proc_macro_error(...)]`.
  arguments: TokenStream2,
  /// The item the attribute annotates.
  annotated: TokenStream2,
}

/// Gives a procedural macro a diagnostics collector and a fallible body.
///
/// Write the function with one extra trailing parameter of type `&mut Diagnostics` and the
/// return type `Result<TokenStream, Abort>`. The attribute removes that parameter, restores the
/// `TokenStream` return type that the compiler requires, and runs the body through
/// `strict_proc_macro_error::entry_point`.
///
/// ```ignore
/// #[proc_macro]
/// #[proc_macro_error]
/// pub fn my_macro(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
///   emit_error!(diagnostics, Span::call_site(), "the compiler shows this and keeps going");
///   abort_call_site!("the compiler shows this and the macro stops")
/// }
/// ```
///
/// The body runs as a closure, so `return` and `?` leave the body with its `Result`.
///
/// # Settings
///
/// `#[proc_macro_error(settings...)]` takes a comma-separated list of:
///
/// - `allow_not_macro`:
///
///   By default the attribute rejects a function that carries none of `#[proc_macro]`,
///   `#[proc_macro_derive]` and `#[proc_macro_attribute]`. This setting accepts such a function.
///   Its rewritten form still returns `proc_macro::TokenStream`.
///
/// - `proc_macro_hack`:
///
///   Shapes the reported errors for `proc-macro-hack` and implies `allow_not_macro`. The
///   attribute applies this setting by itself when it sees `#[proc_macro_hack]` on the function,
///   which requires `#[proc_macro_error]` to come first.
#[allow(
  clippy::single_call_fn,
  reason = "the compiler calls this attribute once per annotated function, and no Rust code calls it"
)]
#[proc_macro_attribute]
pub fn proc_macro_error(arguments: TokenStream, annotated: TokenStream) -> TokenStream {
  let expansion = Expansion {
    arguments: arguments.into(),
    annotated: annotated.clone().into(),
  };
  match expansion.expand() {
    Ok(rewritten) => rewritten.into(),
    Err(error) => {
      let message = error.into_compile_error();
      let original = TokenStream2::from(annotated);
      quote!(#original #message).into()
    }
  }
}

#[cfg(test)]
mod tests {
  use proc_macro2::Span;
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Error;

  #[test]
  fn error_renders_as_a_compile_error_invocation() -> Result<(), ComparisonFailure<String, String>> {
    ensure_eq(
      Error::new(Span::call_site(), "expected `[`").into_compile_error().to_string(),
      quote!(compile_error! { "expected `[`" }).to_string(),
      "a rejected attribute use must become one compile_error invocation with its message",
    )
    .map(drop)
  }
}
