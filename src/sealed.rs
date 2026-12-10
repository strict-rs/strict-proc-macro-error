//! Keeps [`DiagnosticExt`](crate::DiagnosticExt) closed to other crates.

/// Marks the types that may implement a sealed trait of this crate.
pub trait Sealed {}

impl Sealed for crate::Diagnostic {}
