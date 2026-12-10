//! A macro that reports nothing expands to its own tokens.

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;
  use test_crate::ok;

  ok!(it_works);

  #[test]
  fn clean_macro_expands_to_the_function_it_generates() -> Result<(), ComparisonFailure<&'static str, &'static str>> {
    ensure_eq(
      it_works(),
      "generated",
      "a macro body that reports nothing must expand to the tokens it returned",
    )
    .map(drop)
  }
}
