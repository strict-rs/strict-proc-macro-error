//! The diagnostic message and its rendering.

use std::borrow::Cow;

#[cfg(feature = "nightly")]
use proc_macro::Diagnostic as CompilerDiagnostic;
#[cfg(feature = "nightly")]
use proc_macro::Level as CompilerLevel;
use proc_macro2::Literal;
use proc_macro2::Span;
use proc_macro2::TokenStream;
#[cfg(feature = "syn-error")]
use proc_macro2::TokenTree;
use quote::ToTokens;
use quote::quote_spanned;

use crate::Abort;
use crate::Diagnostics;
use crate::SpanRange;
use crate::sealed::Sealed;

/// Represents a diagnostic level
///
/// # Warnings
///
/// Warnings are ignored on stable/beta
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum Level {
  /// The compilation fails.
  Error,
  /// The compilation goes on, and a nightly compiler shows the message.
  Warning,
}

/// Whether an attached line is shown as help or as a note.
#[derive(Debug, Clone, Copy)]
enum SuggestionKind {
  /// Advice on how to fix the problem.
  Help,
  /// Additional information about the problem.
  Note,
}

impl SuggestionKind {
  /// Selects the kind for the word written before `=` in a macro attachment.
  ///
  /// `help` and `hint` are shown as help. Every other word is shown as a note.
  fn named(word: &str) -> Self {
    match word {
      "help" | "hint" => Self::Help,
      _ => Self::Note,
    }
  }

  /// The label the compiler prints before the line.
  const fn label(self) -> &'static str {
    match self {
      Self::Note => "note",
      Self::Help => "help",
    }
  }
}

/// One attached line: its kind, its text, and the spans a nightly compiler points at.
type Suggestion = (SuggestionKind, String, Option<SpanRange>);

/// Represents a single diagnostic message
#[derive(Debug)]
#[must_use = "A diagnostic does nothing unless emitted"]
pub struct Diagnostic {
  /// Whether the message fails the compilation.
  level:       Level,
  /// The tokens the message points at.
  span_range:  SpanRange,
  /// The main message without attached lines.
  msg:         String,
  /// The help and note lines shown under the message.
  suggestions: Vec<Suggestion>,
  /// Further errors reported right after this one.
  children:    Vec<(SpanRange, String)>,
}

/// A collection of methods that do not exist in `proc_macro::Diagnostic`
/// but still useful to have around.
///
/// This trait is sealed and cannot be implemented outside of `strict_proc_macro_error`.
pub trait DiagnosticExt: Sealed {
  /// Create a new diagnostic message that points to the `span_range`.
  ///
  /// This function is the same as `Diagnostic::spanned` but produces considerably
  /// better error messages for multi-token spans on stable.
  fn spanned_range(span_range: impl Into<SpanRange>, level: Level, message: String) -> Self;

  /// Add another error message to self such that it will be emitted right after
  /// the main message.
  ///
  /// This function is the same as `Diagnostic::span_error` but produces considerably
  /// better error messages for multi-token spans on stable.
  #[must_use]
  fn span_range_error(self, span_range: impl Into<SpanRange>, msg: String) -> Self;

  /// Attach a "help" note to your main message, the note will have it's own span on nightly.
  ///
  /// This function is the same as `Diagnostic::span_help` but produces considerably
  /// better error messages for multi-token spans on stable.
  ///
  /// # Span
  ///
  /// The span is ignored on stable, the note effectively inherits its parent's (main message) span
  #[must_use]
  fn span_range_help(self, span_range: impl Into<SpanRange>, msg: String) -> Self;

  /// Attach a note to your main message, the note will have it's own span on nightly.
  ///
  /// This function is the same as `Diagnostic::span_note` but produces considerably
  /// better error messages for multi-token spans on stable.
  ///
  /// # Span
  ///
  /// The span is ignored on stable, the note effectively inherits its parent's (main message) span
  #[must_use]
  fn span_range_note(self, span_range: impl Into<SpanRange>, msg: String) -> Self;
}

impl DiagnosticExt for Diagnostic {
  fn spanned_range(span_range: impl Into<SpanRange>, level: Level, message: String) -> Self {
    Self {
      level,
      span_range: span_range.into(),
      msg: message,
      suggestions: vec![],
      children: vec![],
    }
  }

  fn span_range_error(mut self, span_range: impl Into<SpanRange>, msg: String) -> Self {
    self.children.push((span_range.into(), msg));
    self
  }

  fn span_range_help(mut self, span_range: impl Into<SpanRange>, msg: String) -> Self {
    self.suggestions.push((SuggestionKind::Help, msg, Some(span_range.into())));
    self
  }

  fn span_range_note(mut self, span_range: impl Into<SpanRange>, msg: String) -> Self {
    self.suggestions.push((SuggestionKind::Note, msg, Some(span_range.into())));
    self
  }
}

impl Diagnostic {
  /// Create a new diagnostic message that points to `Span::call_site()`
  #[allow(
    clippy::single_call_fn,
    reason = "public constructor for a diagnostic at the call site, and `OptionExt::expect_or_abort` is its only caller in this crate"
  )]
  pub fn new(level: Level, message: String) -> Self {
    Self::spanned_range(Span::call_site(), level, message)
  }

  /// Create a new diagnostic message that points to the `span`
  pub fn spanned(span: Span, level: Level, message: String) -> Self {
    Self::spanned_range(span, level, message)
  }

  /// Add another error message to self such that it will be emitted right after
  /// the main message.
  pub fn span_error(self, span: Span, msg: String) -> Self {
    self.span_range_error(span, msg)
  }

  /// Attach a "help" note to your main message, the note will have it's own span on nightly.
  ///
  /// # Span
  ///
  /// The span is ignored on stable, the note effectively inherits its parent's (main message) span
  pub fn span_help(self, span: Span, msg: String) -> Self {
    self.span_range_help(span, msg)
  }

  /// Attach a "help" note to your main message.
  pub fn help(mut self, msg: String) -> Self {
    self.suggestions.push((SuggestionKind::Help, msg, None));
    self
  }

  /// Attach a note to your main message, the note will have it's own span on nightly.
  ///
  /// # Span
  ///
  /// The span is ignored on stable, the note effectively inherits its parent's (main message) span
  pub fn span_note(self, span: Span, msg: String) -> Self {
    self.span_range_note(span, msg)
  }

  /// Attach a note to your main message
  pub fn note(mut self, msg: String) -> Self {
    self.suggestions.push((SuggestionKind::Note, msg, None));
    self
  }

  /// Attach a line whose kind is given by a word, as the macros do for `word = "text"`.
  ///
  /// `help` and `hint` attach a "help" line. Every other word attaches a note.
  pub fn suggestion(mut self, suggestion: &str, msg: String) -> Self {
    self.suggestions.push((SuggestionKind::named(suggestion), msg, None));
    self
  }

  /// Attach a line whose kind is given by a word, with its own span on nightly.
  ///
  /// `help` and `hint` attach a "help" line. Every other word attaches a note.
  ///
  /// # Span
  ///
  /// The span is ignored on stable, the line effectively inherits its parent's (main message) span
  pub fn span_suggestion(mut self, span: Span, suggestion: &str, msg: String) -> Self {
    self
      .suggestions
      .push((SuggestionKind::named(suggestion), msg, Some(SpanRange::single_span(span))));
    self
  }

  /// The message of main warning/error (no notes attached)
  #[must_use]
  pub fn message(&self) -> &str {
    &self.msg
  }

  /// Stop the macro and display the diagnostic.
  ///
  /// The result is the `Err` that a macro body returns, so `diagnostic.abort()` can be the last
  /// expression of the body or the operand of `?`.
  ///
  /// # Warnings
  ///
  /// Warnings are not emitted on stable and beta, but the macro stops anyway.
  ///
  /// # Errors
  ///
  /// Always returns the [`Abort`] that carries this diagnostic.
  pub fn abort<Tokens>(self) -> Result<Tokens, Abort> {
    Err(Abort::from(self))
  }

  /// Display the diagnostic while not aborting macro execution.
  ///
  /// # Warnings
  ///
  /// Warnings are ignored on stable/beta
  pub fn emit(self, diagnostics: &mut Diagnostics) {
    diagnostics.record(self);
  }

  /// Whether the diagnostic fails the compilation.
  pub(crate) const fn is_error(&self) -> bool {
    matches!(self.level, Level::Error)
  }

  /// Puts `prefix` and a colon in front of the main message.
  pub(crate) fn prefix_message(&mut self, prefix: &str) {
    self.msg = format!("{prefix}: {}", self.msg);
  }

  /// Hands the diagnostic to the compiler.
  ///
  /// The compiler interface exists only while a macro expansion is running.
  #[cfg(feature = "nightly")]
  #[allow(
    clippy::single_call_fn,
    reason = "the conversion reads every private field, so it stays with the type while the nightly sink decides when to call it"
  )]
  pub(crate) fn report(self) {
    let level = match self.level {
      Level::Warning => CompilerLevel::Warning,
      Level::Error => CompilerLevel::Error,
    };
    let mut reported = CompilerDiagnostic::spanned(self.span_range.collapse().unwrap(), level, self.msg);
    for (kind, message, span_range) in self.suggestions {
      reported = match (kind, span_range) {
        (SuggestionKind::Note, Some(range)) => reported.span_note(range.collapse().unwrap(), message),
        (SuggestionKind::Help, Some(range)) => reported.span_help(range.collapse().unwrap(), message),
        (SuggestionKind::Note, None) => reported.note(message),
        (SuggestionKind::Help, None) => reported.help(message),
      };
    }
    for (span_range, message) in self.children {
      reported = reported.span_error(span_range.collapse().unwrap(), message);
    }
    reported.emit();
  }

  /// The main message followed by its attached lines, laid out the way the compiler prints notes.
  #[allow(
    clippy::single_call_fn,
    reason = "the note layout is one rule of its own, apart from turning the finished text into tokens"
  )]
  fn rendered_message(&self) -> Cow<'_, str> {
    if self.suggestions.is_empty() {
      return Cow::Borrowed(&self.msg);
    }

    let mut message = String::new();
    push_line(&mut message, &self.msg);
    message.push('\n');
    for &(kind, ref text, _) in &self.suggestions {
      message.push_str("  = ");
      message.push_str(kind.label());
      message.push_str(": ");
      push_line(&mut message, text);
    }
    message.push('\n');
    Cow::Owned(message)
  }
}

/// Appends `text` to `buffer` and ends the line unless `text` already does.
fn push_line(buffer: &mut String, text: &str) {
  buffer.push_str(text);
  if !text.ends_with('\n') {
    buffer.push('\n');
  }
}

/// Builds a `compile_error!` invocation that the compiler underlines from `first` to `last`.
///
/// The macro name carries the first span and the braced message carries the last one. The
/// compiler reports the whole invocation, which covers every token in between.
fn compile_error(first: Span, last: Span, message: &str) -> TokenStream {
  let mut literal = Literal::string(message);
  literal.set_span(last);
  let group = quote_spanned!(last=> { #literal } );
  quote_spanned!(first=> compile_error!#group)
}

impl ToTokens for Diagnostic {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match self.level {
      Level::Error => tokens.extend(compile_error(self.span_range.first, self.span_range.last, &self.rendered_message())),
      Level::Warning => {}
    }
    for &(span_range, ref message) in &self.children {
      tokens.extend(compile_error(span_range.first, span_range.last, message));
    }
  }
}

/// The spans of the first message in `error`.
///
/// `syn` exposes the two ends of a message only through the tokens it renders. The first token
/// carries the start, and the braced message carries the end.
#[cfg(feature = "syn-error")]
fn first_message_range(error: &syn::Error) -> SpanRange {
  let mut tokens = error.to_compile_error().into_iter();
  let first = tokens.next().map_or_else(Span::call_site, |token| token.span());
  let last = tokens
    .find_map(|token| match token {
      TokenTree::Group(group) => Some(group.span()),
      TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => None,
    })
    .unwrap_or(first);
  SpanRange {
    first,
    last,
  }
}

#[cfg(feature = "syn-error")]
impl From<syn::Error> for Diagnostic {
  /// Converts the first message into the diagnostic and every combined message into a child.
  fn from(error: syn::Error) -> Self {
    let main = Self::spanned_range(first_message_range(&error), Level::Error, error.to_string());
    error.into_iter().skip(1).fold(main, |diagnostic, child| {
      diagnostic.span_range_error(first_message_range(&child), child.to_string())
    })
  }
}

#[cfg(test)]
mod tests {
  use proc_macro2::Span;
  use proc_macro2::TokenStream;
  use quote::ToTokens as _;
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Diagnostic;
  use super::DiagnosticExt as _;
  use super::Level;
  use crate::Abort;
  use crate::SpanRange;

  /// A failed comparison between rendered and expected text.
  type TextFailure = ComparisonFailure<String, String>;

  /// The start and end column that rendered tokens cover, or the reason their source did not lex.
  type Columns = Result<(usize, usize), String>;

  /// The message an aborted operation returned, if it aborted with one.
  type Aborted = Result<(), Option<String>>;

  /// An error-level diagnostic at the call site.
  fn error(message: &str) -> Diagnostic {
    Diagnostic::new(Level::Error, message.to_owned())
  }

  /// The `compile_error!` invocation that reports `message`.
  fn compile_error(message: &str) -> TokenStream {
    quote!(compile_error! { #message })
  }

  /// Lexes `source`, which gives every token its own span.
  fn lex(source: &str) -> Result<TokenStream, String> {
    source.parse::<TokenStream>().map_err(|error| error.to_string())
  }

  /// The column where the first token of `rendered` starts and the column where its last token
  /// ends.
  fn columns(rendered: &TokenStream) -> (usize, usize) {
    let range = SpanRange::from_tokens(rendered);
    (range.first.start().column, range.last.end().column)
  }

  #[test]
  fn error_renders_as_one_compile_error_with_its_message() -> Result<(), TextFailure> {
    ensure_eq(
      error("unsupported shape").to_token_stream().to_string(),
      compile_error("unsupported shape").to_string(),
      "an error without attachments must render its message unchanged",
    )
    .map(drop)
  }

  #[test]
  fn attached_lines_render_under_the_message_in_order() -> Result<(), TextFailure> {
    let diagnostic = error("This is an error")
      .note("simple note".to_owned())
      .help("simple help".to_owned())
      .span_note(Span::call_site(), "spanned note".to_owned())
      .span_help(Span::call_site(), "spanned help".to_owned());
    ensure_eq(
      diagnostic.to_token_stream().to_string(),
      compile_error("This is an error\n\n  = note: simple note\n  = help: simple help\n  = note: spanned note\n  = help: spanned help\n\n")
        .to_string(),
      "notes and help must follow the message the way the compiler lays out its own notes",
    )
    .map(drop)
  }

  #[test]
  fn attachment_word_selects_help_or_note() -> Result<(), TextFailure> {
    let diagnostic = error("problem")
      .suggestion("help", "first".to_owned())
      .suggestion("hint", "second".to_owned())
      .suggestion("yay", "third".to_owned())
      .span_suggestion(Span::call_site(), "hint", "fourth".to_owned())
      .span_suggestion(Span::call_site(), "wow", "fifth".to_owned());
    ensure_eq(
      diagnostic.to_token_stream().to_string(),
      compile_error("problem\n\n  = help: first\n  = help: second\n  = note: third\n  = help: fourth\n  = note: fifth\n\n").to_string(),
      "`help` and `hint` must attach help, and any other word must attach a note",
    )
    .map(drop)
  }

  #[test]
  fn line_endings_in_messages_are_not_doubled() -> Result<(), TextFailure> {
    ensure_eq(
      error("problem\n").note("detail\n".to_owned()).to_token_stream().to_string(),
      compile_error("problem\n\n  = note: detail\n\n").to_string(),
      "a message or note that already ends its line must not get a second line ending",
    )
    .map(drop)
  }

  #[test]
  fn warning_renders_no_tokens() -> Result<(), TextFailure> {
    ensure_eq(
      Diagnostic::new(Level::Warning, "careful".to_owned())
        .to_token_stream()
        .to_string(),
      String::new(),
      "a warning has no compile_error form",
    )
    .map(drop)
  }

  #[test]
  fn child_errors_render_after_their_parent() -> Result<(), TextFailure> {
    let diagnostic = error("parent")
      .span_error(Span::call_site(), "first child".to_owned())
      .span_range_error(SpanRange::call_site(), "second child".to_owned());
    let (parent, first, second) = (compile_error("parent"), compile_error("first child"), compile_error("second child"));
    ensure_eq(
      diagnostic.to_token_stream().to_string(),
      quote!(#parent #first #second).to_string(),
      "every child must become its own error right after the main one",
    )
    .map(drop)
  }

  #[test]
  fn rendered_error_covers_the_whole_span_range() -> Result<(), ComparisonFailure<Columns, Columns>> {
    ensure_eq(
      lex("first middle last").map(|tokens| {
        let diagnostic = Diagnostic::spanned_range(SpanRange::from_tokens(&tokens), Level::Error, "problem".to_owned());
        columns(&diagnostic.to_token_stream())
      }),
      Ok((0, 17)),
      "the invocation must start at the first span and end at the last one so the compiler underlines both and all between",
    )
    .map(drop)
  }

  #[test]
  fn abort_carries_the_diagnostic_as_an_error() -> Result<(), ComparisonFailure<Aborted, Aborted>> {
    let outcome: Aborted = error("fatal")
      .abort::<()>()
      .map_err(|abort: Abort| abort.diagnostic().map(|diagnostic| diagnostic.message().to_owned()));
    ensure_eq(
      outcome,
      Err(Some("fatal".to_owned())),
      "aborting must return the diagnostic for the collector instead of unwinding",
    )
    .map(drop)
  }

  #[cfg(feature = "syn-error")]
  #[test]
  fn syn_error_message_is_taken_verbatim() -> Result<(), TextFailure> {
    ensure_eq(
      Diagnostic::from(syn::Error::new(Span::call_site(), "expected \"quoted\" text\nand a second line"))
        .to_token_stream()
        .to_string(),
      compile_error("expected \"quoted\" text\nand a second line").to_string(),
      "quotes and line breaks in a syn message must reach the compiler unescaped",
    )
    .map(drop)
  }

  #[cfg(feature = "syn-error")]
  #[test]
  fn combined_syn_errors_become_children_in_order() -> Result<(), TextFailure> {
    let mut combined = syn::Error::new(Span::call_site(), "main");
    combined.combine(syn::Error::new(Span::call_site(), "first child"));
    combined.combine(syn::Error::new(Span::call_site(), "second child"));
    let (main, first, second) = (compile_error("main"), compile_error("first child"), compile_error("second child"));
    ensure_eq(
      Diagnostic::from(combined).to_token_stream().to_string(),
      quote!(#main #first #second).to_string(),
      "every message of a combined syn error must be reported once and in order",
    )
    .map(drop)
  }

  #[cfg(feature = "syn-error")]
  #[test]
  fn syn_error_keeps_both_ends_of_its_tokens() -> Result<(), ComparisonFailure<Columns, Columns>> {
    ensure_eq(
      lex("first middle last").map(|tokens| columns(&Diagnostic::from(syn::Error::new_spanned(&tokens, "problem")).to_token_stream())),
      Ok((0, 17)),
      "a syn error made from several tokens must still be underlined from the first to the last one",
    )
    .map(drop)
  }
}
