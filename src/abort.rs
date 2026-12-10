//! The value that stops a macro expansion.

use crate::Diagnostic;

/// Stops a macro expansion.
///
/// A macro body returns it as the `Err` of its `Result`. It converts from a [`Diagnostic`] and,
/// with the `syn-error` feature, from a `syn::Error`, so `?` works on results that carry either.
/// [`abort!`](crate::abort) builds the diagnostic and returns it in one step.
///
/// [`Diagnostics::abort_if_dirty`](crate::Diagnostics::abort_if_dirty) returns an abort without
/// a diagnostic. It stops the expansion after errors that the collector already holds.
#[derive(Debug)]
#[must_use = "an abort stops the expansion only when the macro body returns it"]
pub struct Abort {
  /// The diagnostic to show, or `None` when the collector already holds the errors.
  diagnostic: Option<Diagnostic>,
}

impl Abort {
  /// Creates the abort that stops an expansion after already emitted errors.
  #[allow(
    clippy::single_call_fn,
    reason = "only the collector may stop an expansion without a new diagnostic, so this constructor is crate-private and has that one \
              caller"
  )]
  pub(crate) const fn after_emitted_errors() -> Self {
    Self {
      diagnostic: None
    }
  }

  /// The diagnostic that caused the abort.
  ///
  /// Returns `None` for an abort that follows already emitted errors.
  #[must_use]
  pub const fn diagnostic(&self) -> Option<&Diagnostic> {
    self.diagnostic.as_ref()
  }

  /// Takes the diagnostic out so that the collector can record it.
  pub(crate) fn into_diagnostic(self) -> Option<Diagnostic> {
    self.diagnostic
  }
}

impl From<Diagnostic> for Abort {
  fn from(diagnostic: Diagnostic) -> Self {
    Self {
      diagnostic: Some(diagnostic),
    }
  }
}

#[cfg(feature = "syn-error")]
impl From<syn::Error> for Abort {
  fn from(error: syn::Error) -> Self {
    Self::from(Diagnostic::from(error))
  }
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Abort;
  use crate::Diagnostic;
  use crate::Level;

  /// The message of the diagnostic that an abort carries.
  type Carried = Option<String>;

  /// The message of the diagnostic inside `abort`.
  fn carried(abort: &Abort) -> Carried {
    abort.diagnostic().map(|diagnostic| diagnostic.message().to_owned())
  }

  #[test]
  fn abort_from_a_diagnostic_carries_that_diagnostic() -> Result<(), ComparisonFailure<Carried, Carried>> {
    ensure_eq(
      carried(&Abort::from(Diagnostic::new(Level::Error, "unsupported input".to_owned()))),
      Some("unsupported input".to_owned()),
      "the diagnostic that causes an abort must stay available to the collector",
    )
    .map(drop)
  }

  #[test]
  fn abort_after_emitted_errors_carries_no_diagnostic() -> Result<(), ComparisonFailure<Carried, Carried>> {
    ensure_eq(
      carried(&Abort::after_emitted_errors()),
      None,
      "an abort that follows emitted errors must not add another one",
    )
    .map(drop)
  }

  #[cfg(feature = "syn-error")]
  #[test]
  fn abort_from_a_syn_error_carries_its_message() -> Result<(), ComparisonFailure<Carried, Carried>> {
    ensure_eq(
      carried(&Abort::from(syn::Error::new(proc_macro2::Span::call_site(), "expected a type"))),
      Some("expected a type".to_owned()),
      "a syn error must convert so that `?` can return it from a macro body",
    )
    .map(drop)
  }
}
