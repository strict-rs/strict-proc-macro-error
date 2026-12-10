//! The collector that owns every diagnostic of one macro expansion.

/// Hands diagnostics to a nightly compiler.
#[cfg(feature = "nightly")]
mod delegate;
/// Stores the diagnostics that become `compile_error!` invocations.
mod fallback;

use proc_macro2::TokenStream;
use quote::quote;

#[cfg(feature = "nightly")]
use self::delegate::Sink;
#[cfg(not(feature = "nightly"))]
use self::fallback::Sink;
use crate::Abort;
use crate::Diagnostic;

/// Collects the diagnostics of one macro expansion.
///
/// The [`macro@proc_macro_error`](crate::proc_macro_error) attribute creates one collector per
/// expansion and passes it to the macro body. [`emit_error!`](crate::emit_error) and
/// [`Diagnostic::emit`] put diagnostics into it. When the body returns, [`finish`](Self::finish)
/// decides what the macro expands to.
///
/// Create a collector yourself to test code that takes one:
///
/// ```
/// use proc_macro2::Span;
/// use proc_macro2::TokenStream;
/// use strict_proc_macro_error::Abort;
/// use strict_proc_macro_error::Diagnostics;
/// use strict_proc_macro_error::emit_error;
///
/// fn check(diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
///   emit_error!(diagnostics, Span::call_site(), "this field needs a type");
///   Ok(TokenStream::new())
/// }
///
/// # fn main() -> Result<(), strict_test_support::PredicateFailure<Result<TokenStream, TokenStream>>> {
/// let mut diagnostics = Diagnostics::new();
/// let outcome = check(&mut diagnostics);
/// // The emitted error replaces the tokens that `check` returned.
/// let expansion = diagnostics.finish(outcome);
/// # strict_test_support::ensure_that(expansion, "an emitted error must fail the expansion", Result::is_err).map(drop)
/// # }
/// ```
#[derive(Debug, Default)]
pub struct Diagnostics {
  /// Where emitted diagnostics go.
  sink:  Sink,
  /// The tokens to emit next to the errors when the expansion fails.
  dummy: Option<TokenStream>,
}

impl Diagnostics {
  /// Creates a collector that holds no diagnostics.
  #[allow(
    clippy::single_call_fn,
    reason = "public so that a test or a caller without the attribute can create a collector, and `entry_point` is the only caller in \
              this crate"
  )]
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Puts `diagnostic` where the compiler will see it.
  pub(crate) fn record(&mut self, diagnostic: Diagnostic) {
    self.sink.record(diagnostic);
  }

  /// Stops the expansion when an error has been emitted.
  ///
  /// Call it after a validation pass that emits its errors, so that later code runs only on
  /// valid input. Warnings do not count.
  ///
  /// # Errors
  ///
  /// Returns an [`Abort`] without a diagnostic when this collector has received an error.
  pub const fn abort_if_dirty(&self) -> Result<(), Abort> {
    if self.sink.is_dirty() {
      Err(Abort::after_emitted_errors())
    } else {
      Ok(())
    }
  }

  /// Sets the tokens that a failed expansion emits next to its errors.
  ///
  /// `compile_error!` does not stop the compiler. It goes on and reports every later use of the
  /// items your macro failed to generate, although the only real problem is the first one. A
  /// dummy implementation gives those uses something to resolve to:
  ///
  /// ```
  /// use proc_macro2::Ident;
  /// use proc_macro2::TokenStream;
  /// use quote::quote;
  /// use strict_proc_macro_error::Abort;
  /// use strict_proc_macro_error::Diagnostics;
  /// use strict_proc_macro_error::abort;
  ///
  /// fn derive_my_trait(name: &Ident, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  ///   // Emitted only if the expansion fails. Without it, every call of
  ///   // `do_thing` would be reported as a second error.
  ///   let previous = diagnostics.set_dummy(quote! {
  ///       impl MyTrait for #name {
  ///           fn do_thing() {}
  ///       }
  ///   });
  ///   # drop(previous);
  ///
  ///   abort!(name, "something's wrong")
  /// }
  /// ```
  ///
  /// Returns the tokens that were set before.
  pub const fn set_dummy(&mut self, dummy: TokenStream) -> Option<TokenStream> {
    self.dummy.replace(dummy)
  }

  /// Appends tokens to the dummy that a failed expansion emits.
  ///
  /// Behaves like [`set_dummy`](Self::set_dummy) when no dummy is set.
  pub fn append_dummy(&mut self, dummy: TokenStream) {
    self.dummy.get_or_insert_with(TokenStream::new).extend(dummy);
  }

  /// Decides what the macro expands to.
  ///
  /// Returns the tokens of `outcome` when the body succeeded and no error was emitted.
  ///
  /// # Errors
  ///
  /// Returns the tokens that report the failure when the body aborted or an error was emitted.
  /// They hold one `compile_error!` invocation for every error the compiler has not received
  /// yet, followed by the dummy tokens.
  pub fn finish<Tokens>(mut self, outcome: Result<Tokens, Abort>) -> Result<Tokens, TokenStream> {
    match outcome {
      Ok(tokens) if !self.sink.is_dirty() => Ok(tokens),
      Ok(_) => Err(self.into_failure()),
      Err(abort) => {
        if let Some(diagnostic) = abort.into_diagnostic() {
          self.record(diagnostic);
        }
        Err(self.into_failure())
      }
    }
  }

  /// Renders the stored errors followed by the dummy tokens.
  fn into_failure(self) -> TokenStream {
    let errors = self.sink.into_errors();
    let dummy = self.dummy;
    quote!( #(#errors)* #dummy )
  }
}

#[cfg(test)]
mod tests {
  use proc_macro2::TokenStream;
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Diagnostics;
  use crate::Abort;
  use crate::Diagnostic;
  use crate::Level;

  /// What an expansion produced as text: the macro's own tokens, or the failure report.
  type Expansion = Result<String, String>;

  /// A failed comparison between an observed and an expected expansion.
  type ExpansionFailure = ComparisonFailure<Expansion, Expansion>;

  /// The dummy that `set_dummy` handed back, and the expansion that followed.
  type Replacement = (Option<String>, Expansion);

  /// A failed comparison between an observed and an expected replacement.
  type ReplacementFailure = Box<ComparisonFailure<Replacement, Replacement>>;

  /// Runs `body` against a fresh collector and finishes the expansion.
  fn expand(body: impl FnOnce(&mut Diagnostics) -> Result<TokenStream, Abort>) -> Expansion {
    let mut diagnostics = Diagnostics::new();
    let outcome = body(&mut diagnostics);
    diagnostics
      .finish(outcome)
      .map(|tokens| tokens.to_string())
      .map_err(|failure| failure.to_string())
  }

  /// An error-level diagnostic at the call site.
  fn error(message: &str) -> Diagnostic {
    Diagnostic::new(Level::Error, message.to_owned())
  }

  /// The tokens that a successful macro body returns in these tests.
  fn generated() -> TokenStream {
    quote! {
        struct Generated;
    }
  }

  #[test]
  fn clean_expansion_returns_the_tokens_of_the_body() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|_| Ok(generated())),
      Ok(generated().to_string()),
      "a body that reports nothing must expand to its own tokens",
    )
    .map(drop)
  }

  #[test]
  fn emitted_errors_replace_the_tokens_of_the_body() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|diagnostics| {
        error("first problem").emit(diagnostics);
        error("second problem").emit(diagnostics);
        Ok(generated())
      }),
      Err(quote!(compile_error! { "first problem" } compile_error! { "second problem" }).to_string()),
      "every emitted error must be reported in order, and the body's tokens must be dropped",
    )
    .map(drop)
  }

  #[test]
  fn abort_is_reported_after_the_errors_emitted_before_it() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|diagnostics| {
        error("emitted").emit(diagnostics);
        error("fatal").abort()
      }),
      Err(quote!(compile_error! { "emitted" } compile_error! { "fatal" }).to_string()),
      "the diagnostic of an abort must follow the errors that were already emitted",
    )
    .map(drop)
  }

  #[test]
  fn warnings_leave_the_expansion_clean() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|diagnostics| {
        Diagnostic::new(Level::Warning, "only a warning".to_owned()).emit(diagnostics);
        diagnostics.abort_if_dirty()?;
        Ok(generated())
      }),
      Ok(generated().to_string()),
      "a warning must neither fail the expansion nor make the collector dirty",
    )
    .map(drop)
  }

  #[test]
  fn dirty_collector_stops_the_body_without_adding_an_error() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|diagnostics| {
        error("invalid field").emit(diagnostics);
        diagnostics.abort_if_dirty()?;
        error("never reached").abort()
      }),
      Err(quote!(compile_error! { "invalid field" }).to_string()),
      "abort_if_dirty must stop the body and report only the errors emitted before it",
    )
    .map(drop)
  }

  #[test]
  fn dummy_tokens_follow_the_errors_of_a_failed_expansion() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|diagnostics| {
        diagnostics.append_dummy(quote!(impl Shape for Circle));
        diagnostics.append_dummy(quote!({}));
        error("unsupported shape").abort()
      }),
      Err(quote!(compile_error! { "unsupported shape" } impl Shape for Circle {}).to_string()),
      "appended dummy tokens must be emitted in order after the errors",
    )
    .map(drop)
  }

  #[test]
  fn setting_a_dummy_replaces_the_previous_one() -> Result<(), ReplacementFailure> {
    let mut diagnostics = Diagnostics::new();
    diagnostics.append_dummy(quote!(
      struct First;
    ));
    let previous = diagnostics
      .set_dummy(quote!(
        struct Second;
      ))
      .map(|tokens| tokens.to_string());
    let expansion = diagnostics
      .finish::<TokenStream>(error("failed").abort())
      .map(|tokens| tokens.to_string())
      .map_err(|failure| failure.to_string());
    ensure_eq(
      (previous, expansion),
      (
        Some(
          quote!(
            struct First;
          )
          .to_string(),
        ),
        Err(quote!(compile_error! { "failed" } struct Second;).to_string()),
      ),
      "set_dummy must hand back the old dummy and emit only the new one",
    )
    .map(drop)
    .map_err(Box::new)
  }

  #[test]
  fn dummy_tokens_are_dropped_when_the_expansion_succeeds() -> Result<(), ExpansionFailure> {
    ensure_eq(
      expand(|diagnostics| {
        diagnostics.append_dummy(quote!(
          struct Dummy;
        ));
        Ok(generated())
      }),
      Ok(generated().to_string()),
      "a dummy is a stand-in for a failed expansion only",
    )
    .map(drop)
  }
}
