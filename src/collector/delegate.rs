//! Hands diagnostics to a nightly compiler through `proc_macro::Diagnostic`.

use super::fallback;
use crate::Diagnostic;

/// Reports diagnostics to the compiler while a macro expansion is running.
///
/// The compiler interface exists only inside an expansion. Outside one, for example in a unit
/// test, diagnostics go to the stored fallback instead.
#[derive(Debug, Default)]
pub(super) struct Sink {
  /// The diagnostics emitted while no compiler was listening.
  stored:   fallback::Sink,
  /// Whether the compiler has received an error.
  reported: bool,
}

impl Sink {
  /// Reports `diagnostic` to the compiler, or stores it when no compiler is listening.
  pub(super) fn record(&mut self, diagnostic: Diagnostic) {
    if proc_macro::is_available() {
      self.reported = self.reported || diagnostic.is_error();
      diagnostic.report();
    } else {
      self.stored.record(diagnostic);
    }
  }

  /// Whether an error has been emitted.
  pub(super) const fn is_dirty(&self) -> bool {
    self.reported || self.stored.is_dirty()
  }

  /// Returns the errors that the compiler has not received.
  pub(super) fn into_errors(self) -> Vec<Diagnostic> {
    self.stored.into_errors()
  }
}
