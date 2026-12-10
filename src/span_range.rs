//! The span pair that lets a diagnostic underline a whole token sequence.

use proc_macro2::Span;
use quote::ToTokens;

/// The first and last span of a token sequence.
///
/// A stable compiler cannot join two spans. A diagnostic therefore keeps both ends, and its
/// rendering makes the compiler underline everything between them.
#[derive(Debug, Clone, Copy)]
#[must_use = "A SpanRange does nothing unless used"]
pub struct SpanRange {
  /// The span of the first token.
  pub first: Span,
  /// The span of the last token.
  pub last:  Span,
}

impl SpanRange {
  /// Create a range with the `first` and `last` spans being the same.
  pub const fn single_span(span: Span) -> Self {
    Self {
      first: span, last: span
    }
  }

  /// Create a `SpanRange` resolving at call site.
  pub fn call_site() -> Self {
    Self::single_span(Span::call_site())
  }

  /// Construct span range from a `TokenStream`. This method always preserves all the
  /// range.
  ///
  /// ### Note
  ///
  /// If the stream is empty, the result is `SpanRange::call_site()`. If the stream
  /// consists of only one `TokenTree`, the result is `SpanRange::single_span(tt.span())`
  /// that doesn't lose anything.
  #[allow(
    clippy::single_call_fn,
    reason = "public constructor for a caller that holds tokens, and the macros reach it through the `SpanSource` implementation for \
              references"
  )]
  pub fn from_tokens(tokens: &dyn ToTokens) -> Self {
    let mut spans = tokens.to_token_stream().into_iter().map(|token| token.span());
    let first = spans.next().unwrap_or_else(Span::call_site);
    let last = spans.last().unwrap_or(first);

    Self {
      first,
      last,
    }
  }

  /// Join two span ranges. The resulting range will start at `self.first` and end at
  /// `other.last`.
  pub fn join_range(self, other: impl Into<Self>) -> Self {
    Self {
      first: self.first,
      last:  other.into().last,
    }
  }

  /// Collapse the range into single span, preserving as much information as possible.
  #[must_use]
  pub fn collapse(self) -> Span {
    self.first.join(self.last).unwrap_or(self.first)
  }
}

impl From<Span> for SpanRange {
  fn from(span: Span) -> Self {
    Self::single_span(span)
  }
}

impl From<proc_macro::Span> for SpanRange {
  fn from(span: proc_macro::Span) -> Self {
    Self::single_span(span.into())
  }
}

/// A value that tells a diagnostic macro where to point.
///
/// The first argument of [`diagnostic!`](crate::diagnostic) and of the macros built on it must
/// implement this trait. It is implemented for [`Span`], for [`proc_macro::Span`], for
/// [`SpanRange`], and for a reference to any type that implements [`ToTokens`].
///
/// Prefer passing the tokens themselves over calling `.span()` on them. A stable compiler
/// keeps only the first token of a joined span, while the tokens give both ends of the range.
///
/// The [`ToTokens`] implementation is on the reference so that it cannot overlap with the span
/// types. The macros call the method on a borrowed argument, which selects a span type first and
/// the token implementation otherwise.
pub trait SpanSource {
  /// Returns the spans that the diagnostic underlines.
  fn span_range(&self) -> SpanRange;
}

impl SpanSource for Span {
  fn span_range(&self) -> SpanRange {
    SpanRange::single_span(*self)
  }
}

impl SpanSource for proc_macro::Span {
  fn span_range(&self) -> SpanRange {
    SpanRange::from(*self)
  }
}

impl SpanSource for SpanRange {
  fn span_range(&self) -> Self {
    *self
  }
}

impl<Tokens: ToTokens> SpanSource for &Tokens {
  fn span_range(&self) -> SpanRange {
    SpanRange::from_tokens(*self)
  }
}

#[cfg(test)]
mod tests {
  use proc_macro2::Span;
  use proc_macro2::TokenStream;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::SpanRange;
  use super::SpanSource as _;

  /// The start and end column that a range covers, or the reason its source did not lex.
  type Columns = Result<(usize, usize), String>;

  /// A failed comparison between observed and expected columns.
  type ColumnsFailure = ComparisonFailure<Columns, Columns>;

  /// The columns of three ranges taken from one source, or the reason it did not lex.
  type ThreeRanges = Result<[(usize, usize); 3], String>;

  /// A failed comparison between three observed and three expected ranges.
  type ThreeRangesFailure = Box<ComparisonFailure<ThreeRanges, ThreeRanges>>;

  /// Lexes `source`, which gives every token its own span.
  fn lex(source: &str) -> Result<TokenStream, String> {
    source.parse::<TokenStream>().map_err(|error| error.to_string())
  }

  /// The column where `covered` starts and the column where it ends.
  fn columns(covered: impl Into<SpanRange>) -> (usize, usize) {
    let range: SpanRange = covered.into();
    (range.first.start().column, range.last.end().column)
  }

  #[test]
  fn token_sequence_is_covered_from_its_first_to_its_last_token() -> Result<(), ColumnsFailure> {
    for (source, expected) in [("alpha beta gamma", (0, 16)), ("  beta", (2, 6))] {
      ensure_eq(
        lex(source).map(|tokens| columns(SpanRange::from_tokens(&tokens))),
        Ok(expected),
        "the range must start at the first token and end at the last one, which for one token is that token alone",
      )
      .map(drop)?;
    }
    Ok(())
  }

  #[test]
  fn empty_token_sequence_points_at_the_call_site() -> Result<(), ColumnsFailure> {
    let observed: Columns = Ok(columns(SpanRange::from_tokens(&TokenStream::new())));
    ensure_eq(
      observed,
      Ok(columns(SpanRange::call_site())),
      "a sequence without tokens has no span of its own",
    )
    .map(drop)
  }

  #[test]
  fn joined_range_keeps_the_start_of_one_and_the_end_of_the_other() -> Result<(), ColumnsFailure> {
    ensure_eq(
      lex("alpha beta gamma").map(|tokens| {
        let mut spans = tokens.into_iter().map(|token| token.span());
        let start = spans.next().map_or_else(SpanRange::call_site, SpanRange::single_span);
        let end = spans.last().unwrap_or_else(Span::call_site);
        columns(start.join_range(end))
      }),
      Ok((0, 16)),
      "joining must run from the receiver's first span to the argument's last span",
    )
    .map(drop)
  }

  #[test]
  fn collapsed_range_is_one_span_over_everything_when_both_ends_share_a_source() -> Result<(), ColumnsFailure> {
    ensure_eq(
      lex("alpha beta gamma").map(|tokens| columns(SpanRange::single_span(SpanRange::from_tokens(&tokens).collapse()))),
      Ok((0, 16)),
      "two spans of one source must collapse into the span between them",
    )
    .map(drop)
  }

  #[test]
  fn collapsed_range_falls_back_to_its_first_span_across_sources() -> Result<(), ColumnsFailure> {
    ensure_eq(
      lex("alpha").and_then(|head| {
        lex("  omega").map(|tail| {
          let range = SpanRange::from_tokens(&head).join_range(SpanRange::from_tokens(&tail));
          columns(SpanRange::single_span(range.collapse()))
        })
      }),
      Ok((0, 5)),
      "spans of different sources cannot be joined, so the first one must be kept",
    )
    .map(drop)
  }

  #[test]
  fn every_span_source_reports_the_range_it_stands_for() -> Result<(), ThreeRangesFailure> {
    ensure_eq(
      lex("alpha beta gamma").map(|tokens| {
        let whole = SpanRange::from_tokens(&tokens);
        [
          columns((&tokens).span_range()),
          columns(whole.span_range()),
          columns(whole.last.span_range()),
        ]
      }),
      Ok([(0, 16), (0, 16), (11, 16)]),
      "tokens and a range must keep both ends, and a single span must be both ends",
    )
    .map(drop)
    .map_err(Box::new)
  }
}
