//! Stores the diagnostics that become `compile_error!` invocations.

use crate::Diagnostic;

/// Keeps emitted errors until the expansion finishes.
///
/// A stable compiler has no channel for warnings, so this store drops them.
#[derive(Debug, Default)]
pub(super) struct Sink {
  /// The errors to render, in the order they were emitted.
  errors: Vec<Diagnostic>,
}

impl Sink {
  /// Keeps `diagnostic` when it is an error.
  pub(super) fn record(&mut self, diagnostic: Diagnostic) {
    if diagnostic.is_error() {
      self.errors.push(diagnostic);
    }
  }

  /// Whether an error has been emitted.
  pub(super) const fn is_dirty(&self) -> bool {
    !self.errors.is_empty()
  }

  /// Returns the errors that still have to be rendered.
  pub(super) fn into_errors(self) -> Vec<Diagnostic> {
    self.errors
  }
}
