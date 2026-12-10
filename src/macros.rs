//! The format-like macros that build, emit and abort with diagnostics.

/// Build a [`Diagnostic`](crate::Diagnostic) from format-like arguments.
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! diagnostic {
    // Creates the diagnostic once its message is one expression.
    (@new $span:expr, $level:expr, $message:expr) => {{
        use $crate::SpanSource as _;
        <$crate::Diagnostic as $crate::DiagnosticExt>::spanned_range((&$span).span_range(), $level, $message)
    }};

    // Attaches the lines written after the message, one per step.
    (@attach $diagnostic:ident) => {};

    (@attach $diagnostic:ident $kind:ident =? $span:expr => $msg:expr $(,)? $(; $($rest:tt)*)?) => {
        if let ::core::option::Option::Some(message) = $msg {
            $diagnostic =
                $diagnostic.span_suggestion($span.into(), ::core::stringify!($kind), ::std::string::ToString::to_string(&message));
        }
        $crate::diagnostic!(@attach $diagnostic $($($rest)*)?);
    };
    (@attach $diagnostic:ident $kind:ident =? $msg:expr $(,)? $(; $($rest:tt)*)?) => {
        if let ::core::option::Option::Some(message) = $msg {
            $diagnostic = $diagnostic.suggestion(::core::stringify!($kind), ::std::string::ToString::to_string(&message));
        }
        $crate::diagnostic!(@attach $diagnostic $($($rest)*)?);
    };

    (@attach $diagnostic:ident $kind:ident = $span:expr => $fmt:expr, $($args:expr),+ $(,)? $(; $($rest:tt)*)?) => {
        $diagnostic = $diagnostic.span_suggestion($span.into(), ::core::stringify!($kind), ::std::format!($fmt, $($args),+));
        $crate::diagnostic!(@attach $diagnostic $($($rest)*)?);
    };
    (@attach $diagnostic:ident $kind:ident = $span:expr => $msg:expr $(,)? $(; $($rest:tt)*)?) => {
        $diagnostic = $diagnostic.span_suggestion($span.into(), ::core::stringify!($kind), ::std::string::ToString::to_string(&$msg));
        $crate::diagnostic!(@attach $diagnostic $($($rest)*)?);
    };
    (@attach $diagnostic:ident $kind:ident = $fmt:expr, $($args:expr),+ $(,)? $(; $($rest:tt)*)?) => {
        $diagnostic = $diagnostic.suggestion(::core::stringify!($kind), ::std::format!($fmt, $($args),+));
        $crate::diagnostic!(@attach $diagnostic $($($rest)*)?);
    };
    (@attach $diagnostic:ident $kind:ident = $msg:expr $(,)? $(; $($rest:tt)*)?) => {
        $diagnostic = $diagnostic.suggestion(::core::stringify!($kind), ::std::string::ToString::to_string(&$msg));
        $crate::diagnostic!(@attach $diagnostic $($($rest)*)?);
    };

    // Converts a value that already is an error.
    ($err:expr) => { $crate::Diagnostic::from($err) };

    // Span, level and message, followed by attached lines.
    ($span:expr, $level:expr, $fmt:expr, $($args:expr),+ $(,)? ; $($rest:tt)+) => {{
        let mut diagnostic = $crate::diagnostic!(@new $span, $level, ::std::format!($fmt, $($args),+));
        $crate::diagnostic!(@attach diagnostic $($rest)+);
        diagnostic
    }};
    ($span:expr, $level:expr, $msg:expr $(,)? ; $($rest:tt)+) => {{
        let mut diagnostic = $crate::diagnostic!(@new $span, $level, ::std::string::ToString::to_string(&$msg));
        $crate::diagnostic!(@attach diagnostic $($rest)+);
        diagnostic
    }};

    // Span, level and message.
    ($span:expr, $level:expr, $fmt:expr, $($args:expr),+ $(,)?) => {
        $crate::diagnostic!(@new $span, $level, ::std::format!($fmt, $($args),+))
    };
    ($span:expr, $level:expr, $msg:expr $(,)?) => {
        $crate::diagnostic!(@new $span, $level, ::std::string::ToString::to_string(&$msg))
    };
}

/// Stop the macro right now and display the error.
///
/// Expands to `return Err(...)`, so it works in a function or closure whose error type converts
/// from [`Diagnostic`](crate::Diagnostic). That is the case for [`Abort`](crate::Abort) and for
/// `Diagnostic` itself.
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! abort {
    ($err:expr) => {
        return ::core::result::Result::Err(::core::convert::From::from($crate::diagnostic!($err)))
    };

    ($span:expr, $($tts:tt)*) => {
        return ::core::result::Result::Err(::core::convert::From::from($crate::diagnostic!($span, $crate::Level::Error, $($tts)*)))
    };
}

/// Shortcut for `abort!(Span::call_site(), msg...)`.
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! abort_call_site {
    ($($tts:tt)*) => {
        $crate::abort!($crate::SpanRange::call_site(), $($tts)*)
    };
}

/// Emit an error while not aborting the proc-macro right away.
///
/// The first argument is the [`Diagnostics`](crate::Diagnostics) collector of the expansion.
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! emit_error {
    ($diagnostics:expr, $err:expr $(,)?) => {
        $crate::Diagnostic::emit($crate::diagnostic!($err), $diagnostics)
    };

    ($diagnostics:expr, $span:expr, $($tts:tt)*) => {
        $crate::Diagnostic::emit($crate::diagnostic!($span, $crate::Level::Error, $($tts)*), $diagnostics)
    };
}

/// Shortcut for `emit_error!(diagnostics, Span::call_site(), ...)`.
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! emit_call_site_error {
    ($diagnostics:expr, $($tts:tt)*) => {
        $crate::emit_error!($diagnostics, $crate::SpanRange::call_site(), $($tts)*)
    };
}

/// Emit a warning. Warnings are not errors and compilation won't fail because of them.
///
/// **Does nothing on stable**
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! emit_warning {
    ($diagnostics:expr, $span:expr, $($tts:tt)*) => {
        $crate::Diagnostic::emit($crate::diagnostic!($span, $crate::Level::Warning, $($tts)*), $diagnostics)
    };
}

/// Shortcut for `emit_warning!(diagnostics, Span::call_site(), ...)`.
///
/// **Does nothing on stable**
///
/// # Syntax
///
/// See [the crate documentation](crate#syntax).
#[macro_export]
macro_rules! emit_call_site_warning {
    ($diagnostics:expr, $($tts:tt)*) => {
        $crate::emit_warning!($diagnostics, $crate::SpanRange::call_site(), $($tts)*)
    };
}

#[cfg(test)]
mod tests {
  use proc_macro2::Span;
  use proc_macro2::TokenStream;
  use quote::ToTokens as _;
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use crate::Abort;
  use crate::Diagnostic;
  use crate::Diagnostics;
  use crate::Level;
  use crate::SpanRange;

  /// A failed comparison between rendered and expected text.
  type TextFailure = ComparisonFailure<String, String>;

  /// The main messages of four diagnostics.
  type Messages = [String; 4];

  /// A failed comparison between observed and expected messages.
  type MessagesFailure = Box<ComparisonFailure<Messages, Messages>>;

  /// The message a body aborted with, if it aborted with one.
  type Aborted = Result<(), Option<String>>;

  /// A failed comparison between three observed and three expected aborts.
  type AbortedFailure = Box<ComparisonFailure<[Aborted; 3], [Aborted; 3]>>;

  /// What an expansion produced as text: the macro's own tokens, or the failure report.
  type Expansion = Result<String, String>;

  /// The start and end column of three diagnostics, or the reason their source did not lex.
  type Columns = Result<[(usize, usize); 3], String>;

  /// A failed comparison between observed and expected columns.
  type ColumnsFailure = Box<ComparisonFailure<Columns, Columns>>;

  /// The `compile_error!` invocation that reports `message`.
  fn compile_error(message: &str) -> TokenStream {
    quote!(compile_error! { #message })
  }

  /// Runs `body` and returns the message of the diagnostic it aborted with.
  fn aborted<Failure: Into<Abort>>(body: impl FnOnce() -> Result<(), Failure>) -> Aborted {
    body().map_err(|failure| {
      let abort: Abort = failure.into();
      abort.diagnostic().map(|diagnostic| diagnostic.message().to_owned())
    })
  }

  /// The column where the rendered `diagnostic` starts and the column where it ends.
  fn columns(diagnostic: &Diagnostic) -> (usize, usize) {
    let range = SpanRange::from_tokens(&diagnostic.to_token_stream());
    (range.first.start().column, range.last.end().column)
  }

  #[test]
  fn message_is_one_value_or_a_format_string_with_arguments() -> Result<(), MessagesFailure> {
    let span = Span::call_site();
    ensure_eq(
      [
        diagnostic!(span, Level::Error, "plain message"),
        diagnostic!(span, Level::Error, "plain message",),
        diagnostic!(span, Level::Error, "{} and {}", "first", 2),
        diagnostic!(span, Level::Error, "{} and {}", "first", 2,),
      ]
      .map(|diagnostic| diagnostic.message().to_owned()),
      ["plain message", "plain message", "first and 2", "first and 2"].map(str::to_owned),
      "one value is shown as it is, more values are formatted, and a trailing comma changes nothing",
    )
    .map(drop)
    .map_err(Box::new)
  }

  #[test]
  fn attached_lines_accept_every_documented_form() -> Result<(), TextFailure> {
    let span = Span::call_site();
    let present = Some("Some note");
    let absent: Option<&str> = None;
    let diagnostic = diagnostic! {
        span, Level::Error, "This is {} error", "an";

        note = "simple note";
        help = "simple help";
        hint = "simple hint";
        yay = "simple yay";

        note = "format {} {}", "note", 2,;

        note =? present;
        note =? absent;

        note = span => "spanned simple note",;
        note = span => "spanned format {}", "note";
        note =? span => present;
        note =? span => absent;
    };
    ensure_eq(
      diagnostic.to_token_stream().to_string(),
      compile_error(
        "This is an error\n\n  = note: simple note\n  = help: simple help\n  = help: simple hint\n  = note: simple yay\n  = note: format \
         note 2\n  = note: Some note\n  = note: spanned simple note\n  = note: spanned format note\n  = note: Some note\n\n",
      )
      .to_string(),
      "every attachment form must add its line, and an absent optional line must add nothing",
    )
    .map(drop)
  }

  #[test]
  fn attached_lines_follow_a_single_message_too() -> Result<(), TextFailure> {
    let diagnostic = diagnostic!(Span::call_site(), Level::Error, "problem"; help = "try this");
    ensure_eq(
      diagnostic.to_token_stream().to_string(),
      compile_error("problem\n\n  = help: try this\n\n").to_string(),
      "a message without format arguments must accept attachments as well",
    )
    .map(drop)
  }

  #[test]
  fn span_argument_may_be_tokens_a_range_or_a_span() -> Result<(), ColumnsFailure> {
    let observed = "alpha beta gamma"
      .parse::<TokenStream>()
      .map(|tokens| {
        let range = SpanRange::from_tokens(&tokens);
        [
          columns(&diagnostic!(tokens, Level::Error, "tokens")),
          columns(&diagnostic!(range, Level::Error, "range")),
          columns(&diagnostic!(range.last, Level::Error, "span")),
        ]
      })
      .map_err(|error| error.to_string());
    ensure_eq(
      observed,
      Ok([(0, 16), (0, 16), (11, 16)]),
      "tokens and a range must be underlined from end to end, and a span must be underlined alone",
    )
    .map(drop)
    .map_err(Box::new)
  }

  #[cfg(feature = "syn-error")]
  #[test]
  fn single_argument_is_converted_into_a_diagnostic() -> Result<(), TextFailure> {
    ensure_eq(
      diagnostic!(syn::Error::new(Span::call_site(), "from syn")).message().to_owned(),
      "from syn".to_owned(),
      "a lone argument must go through its conversion into a diagnostic",
    )
    .map(drop)
  }

  #[test]
  fn abort_returns_its_diagnostic_as_the_error() -> Result<(), AbortedFailure> {
    ensure_eq(
      [
        aborted(|| -> Result<(), Abort> { abort!(Span::call_site(), "fatal {}", "problem"; help = "fix it") }),
        aborted(|| -> Result<(), Abort> { abort_call_site!("fatal at the call site") }),
        aborted(|| -> Result<(), Diagnostic> { abort!(Span::call_site(), "plain diagnostic") }),
      ],
      [
        Err(Some("fatal problem".to_owned())),
        Err(Some("fatal at the call site".to_owned())),
        Err(Some("plain diagnostic".to_owned())),
      ],
      "each abort form must leave its body with the diagnostic it describes, whichever error type the body returns",
    )
    .map(drop)
    .map_err(Box::new)
  }

  #[cfg(feature = "syn-error")]
  #[test]
  fn abort_converts_a_single_error_argument() -> Result<(), ComparisonFailure<Aborted, Aborted>> {
    ensure_eq(
      aborted(|| -> Result<(), Abort> { abort!(syn::Error::new(Span::call_site(), "converted")) }),
      Err(Some("converted".to_owned())),
      "a lone argument must be converted and returned as the abort",
    )
    .map(drop)
  }

  #[test]
  fn emitted_errors_are_collected_and_warnings_are_not() -> Result<(), ComparisonFailure<Expansion, Expansion>> {
    let mut diagnostics = Diagnostics::new();
    let span = Span::call_site();
    emit_error!(&mut diagnostics, span, "spanned {}", 1);
    emit_warning!(&mut diagnostics, span, "spanned warning");
    emit_call_site_error!(&mut diagnostics, "at the call site");
    emit_call_site_warning!(&mut diagnostics, "warning at the call site");
    emit_error!(&mut diagnostics, Diagnostic::new(Level::Error, "prebuilt".to_owned()));
    let expansion: Expansion = diagnostics
      .finish(Ok(TokenStream::new()))
      .map(|tokens| tokens.to_string())
      .map_err(|failure| failure.to_string());

    let (first, second, third) = (
      compile_error("spanned 1"),
      compile_error("at the call site"),
      compile_error("prebuilt"),
    );
    ensure_eq(
      expansion,
      Err(quote!(#first #second #third).to_string()),
      "every emitted error must reach the collector in order, and a warning must not fail the expansion",
    )
    .map(drop)
  }
}
