//! Procedural macros that drive `strict-proc-macro-error` in its compiler tests.
//!
//! Each macro uses one part of the API on purpose. The expected compiler output of every macro is
//! recorded next to the fixtures in `tests/ui` and `tests/ui-nightly`.

use proc_macro::Span as CompilerSpan;
use proc_macro::TokenStream;
use proc_macro2::Span;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use strict_proc_macro_error::Abort;
use strict_proc_macro_error::Diagnostic;
use strict_proc_macro_error::Diagnostics;
use strict_proc_macro_error::Level;
use strict_proc_macro_error::OptionExt as _;
use strict_proc_macro_error::ResultExt as _;
use strict_proc_macro_error::SpanRange;
use strict_proc_macro_error::abort;
use strict_proc_macro_error::abort_call_site;
use strict_proc_macro_error::diagnostic;
use strict_proc_macro_error::emit_call_site_error;
use strict_proc_macro_error::emit_call_site_warning;
use strict_proc_macro_error::emit_error;
use strict_proc_macro_error::emit_warning;
use strict_proc_macro_error::proc_macro_error;

/// Takes the next span that a fixture passed to its macro.
fn next_span(spans: &mut impl Iterator<Item = CompilerSpan>) -> Result<CompilerSpan, Abort> {
  spans.next().expect_or_abort("the fixture passed too few tokens")
}

/// The spans of the tokens in `input`, skipping the commas between them.
fn argument_spans(input: TokenStream) -> impl Iterator<Item = CompilerSpan> {
  input.into_iter().step_by(2).map(|token| token.span())
}

// Macros and Diagnostic

/// Aborts with a message that is a `syn::Error`.
#[proc_macro]
#[proc_macro_error]
pub fn abort_from(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  abort!(span, syn::Error::new(Span::call_site(), "abort!(span, from) test"))
}

/// Aborts with a message that is one string.
#[proc_macro]
#[proc_macro_error]
pub fn abort_to_string(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  abort!(span, "abort!(span, single_expr) test")
}

/// Aborts with a formatted message.
#[proc_macro]
#[proc_macro_error]
pub fn abort_format(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  abort!(span, "abort!(span, expr1, {}) test", "expr2")
}

/// Aborts at the call site.
#[proc_macro]
#[proc_macro_error]
pub fn abort_call_site_test(_: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  abort_call_site!("abort_call_site! test")
}

/// Aborts through `Diagnostic::abort`.
#[proc_macro]
#[proc_macro_error]
pub fn direct_abort(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  Diagnostic::spanned(span.into(), Level::Error, "Diagnostic::abort() test".into()).abort()
}

/// Emits one error through every emitting macro and through `Diagnostic::emit`.
#[proc_macro]
#[proc_macro_error]
pub fn emit(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let mut spans = argument_spans(input);
  emit_error!(
    diagnostics,
    next_span(&mut spans)?,
    syn::Error::new(Span::call_site(), "emit!(span, from) test")
  );
  emit_error!(diagnostics, next_span(&mut spans)?, "emit!(span, expr1, {}) test", "expr2");
  emit_error!(diagnostics, next_span(&mut spans)?, "emit!(span, single_expr) test");
  Diagnostic::spanned(next_span(&mut spans)?.into(), Level::Error, "Diagnostic::emit() test".into()).emit(diagnostics);

  emit_call_site_error!(diagnostics, "emit_call_site_error!(expr) test");

  // A stable compiler shows no warnings. These calls check that the macros compile.
  emit_warning!(diagnostics, next_span(&mut spans)?, "emit_warning! test");
  emit_call_site_warning!(diagnostics, "emit_call_site_warning! test");

  Ok(quote!().into())
}

// Notes

/// Reports "This is an error" at the first token of `$input` with one attached line of every form.
///
/// `$report` is the reporting macro, and `$leading` holds the arguments it takes before the span.
/// The same lines therefore go through `abort!` and through `emit_error!`.
macro_rules! report_with_every_note_form {
    ($report:ident ! ($($leading:tt)*), $input:expr) => {{
        let mut spans = argument_spans($input);
        let span = next_span(&mut spans)?;
        let span2 = next_span(&mut spans)?;

        let some_note = Some("Some note");
        let none_note: Option<&'static str> = None;

        $report! {
            $($leading)* span, "This is {} error", "an";

            note = "simple note";
            help = "simple help";
            hint = "simple hint";
            yay = "simple yay";

            note = "format {}", "note";

            note =? some_note;
            note =? none_note;

            note = span2 => "spanned simple note";
            help = span2 => "spanned simple help";
            note = span2 => "spanned format {}", "note";
            note =? span2 => some_note;
            note =? span2 => none_note;
        }
    }};
}

/// Aborts with one attached line of every form.
#[proc_macro]
#[proc_macro_error]
pub fn abort_notes(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  report_with_every_note_form!(abort!(), input)
}

/// Emits an error with one attached line of every form.
#[proc_macro]
#[proc_macro_error]
pub fn emit_notes(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  report_with_every_note_form!(emit_error!(diagnostics,), input);
  Ok(quote!().into())
}

// Extension traits

/// Aborts because an `Option` is empty.
#[proc_macro]
#[proc_macro_error]
pub fn option_ext(_input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let none: Option<()> = None;
  none.expect_or_abort("Option::expect_or_abort() test")?;
  Ok(quote!().into())
}

/// Aborts with the error of a `Result`.
#[proc_macro]
#[proc_macro_error]
pub fn result_unwrap_or_abort(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  let err = Diagnostic::spanned(span.into(), Level::Error, "Result::unwrap_or_abort() test".to_owned());
  let res: Result<(), _> = Err(err);
  res.unwrap_or_abort()?;
  Ok(quote!().into())
}

/// Aborts with the error of a `Result` and a message in front of it.
#[proc_macro]
#[proc_macro_error]
pub fn result_expect_or_abort(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  let err = Diagnostic::spanned(span.into(), Level::Error, "Result::expect_or_abort() test".to_owned());
  let res: Result<(), _> = Err(err);
  res.expect_or_abort("BOOM")?;
  Ok(quote!().into())
}

// Dummy

/// Aborts after setting a dummy implementation.
#[proc_macro]
#[proc_macro_error]
pub fn dummy(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  drop(diagnostics.set_dummy(quote! {
      impl Default for NeedDefault {
          fn default() -> Self { NeedDefault::A }
      }
  }));

  abort!(span, "set_dummy test")
}

/// Aborts after building a dummy implementation in two steps.
#[proc_macro]
#[proc_macro_error]
pub fn append_dummy(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let span = next_span(&mut argument_spans(input))?;
  drop(diagnostics.set_dummy(quote! {
      impl Default for NeedDefault
  }));

  diagnostics.append_dummy(quote!({
    fn default() -> Self {
      NeedDefault::A
    }
  }));

  abort!(span, "append_dummy test")
}

// Success

/// Generates a function with the given name that returns `"generated"`.
#[proc_macro]
#[proc_macro_error]
pub fn ok(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let name = TokenStream2::from(input);
  Ok(quote!(fn #name() -> &'static str { "generated" }).into())
}

/// Emits a warning at the given name and still generates a function with that name.
#[proc_macro]
#[proc_macro_error]
pub fn warned(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let name = TokenStream2::from(input);
  emit_warning!(diagnostics, name, "warned! test");
  Ok(quote!(fn #name() {}).into())
}

// Multiple tokens

/// Aborts at every token of the annotated item.
#[proc_macro_attribute]
#[proc_macro_error]
pub fn multiple_tokens(_: TokenStream, input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let annotated = TokenStream2::from(input);
  abort!(annotated, "...")
}

/// Emits an error at a whole type by passing the type's tokens.
#[proc_macro]
#[proc_macro_error]
pub fn to_tokens_span(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let ty: syn::Type = syn::parse(input)?;
  emit_error!(diagnostics, ty, "whole type");
  Ok(quote!().into())
}

/// Aborts at a range built from two tokens.
#[proc_macro]
#[proc_macro_error]
pub fn explicit_span_range(input: TokenStream, _diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let mut spans = argument_spans(input);
  let first = Span::from(next_span(&mut spans)?);
  let last = Span::from(spans.nth(1).expect_or_abort("the fixture passed too few tokens")?);
  abort!(
    SpanRange {
      first,
      last
    },
    "explicit SpanRange"
  )
}

// Children messages

/// Emits an error with a child, then aborts with a combined `syn::Error`.
#[proc_macro]
#[proc_macro_error]
pub fn children_messages(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> {
  let mut spans = argument_spans(input);
  diagnostic!(next_span(&mut spans)?, Level::Error, "main macro message")
    .span_error(next_span(&mut spans)?.into(), "child message".into())
    .emit(diagnostics);

  let mut main = syn::Error::new(next_span(&mut spans)?.into(), "main syn::Error");
  let child = syn::Error::new(next_span(&mut spans)?.into(), "child syn::Error");
  main.combine(child);
  Diagnostic::from(main).abort()
}
