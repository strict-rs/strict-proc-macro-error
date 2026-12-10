//! The compiler shows each diagnostic at the tokens it points at.
//!
//! Without the `nightly` feature the fixtures in `tests/ui` are compared with the `compile_error!`
//! rendering. That comparison runs on the stable compiler and on the nightly compiler that measures
//! coverage, so a fixture there must render the same on both.
//!
//! With the `nightly` feature the macros in `test-crate` report through the compiler, and the
//! fixtures in `tests/ui-nightly` are compared with that rendering.

#[cfg(test)]
mod tests {
  /// The fixtures whose recorded output is the `compile_error!` rendering.
  #[cfg(not(feature = "nightly"))]
  const FIXTURES: &str = "tests/ui/*.rs";

  /// The fixtures whose recorded output is what the nightly backend reports through the compiler.
  #[cfg(feature = "nightly")]
  const FIXTURES: &str = "tests/ui-nightly/*.rs";

  #[test]
  fn ui() -> Result<(), trybuild::TryBuildError> {
    let mut cases = trybuild::TestCases::new();
    cases.compile_fail(FIXTURES);
    cases.run()
  }
}
