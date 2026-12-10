//! Rewrites the annotated function into a procedural-macro entry point.

/// Splits the annotated item into attributes, signature and body.
mod parse;
/// Reads the options passed to the attribute.
mod settings;
/// Splits the function signature into the parts the rewrite replaces.
mod signature;

use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::quote;

use self::parse::Item;
use self::settings::Setting;
use self::settings::Settings;
use self::signature::Signature;
use crate::Error;
use crate::Expansion;
use crate::Result;

/// The attributes that mark a function as a procedural macro.
const MACRO_ATTRIBUTES: [&str; 3] = ["proc_macro", "proc_macro_derive", "proc_macro_attribute"];

/// The attribute that `proc-macro-hack` puts on its macros.
const HACK_ATTRIBUTE: [&str; 1] = ["proc_macro_hack"];

/// The message for a function that is not a procedural macro.
const NOT_A_MACRO: &str = "#[proc_macro_error] attribute can be used only with procedural macros\n\n  = hint: if you are really sure that \
                           #[proc_macro_error] should be applied to this exact function, use #[proc_macro_error(allow_not_macro)]";

impl Expansion {
  /// Rewrites the annotated function so its body runs through `entry_point`.
  ///
  /// The rewritten function takes every parameter except the trailing collector and returns
  /// `proc_macro::TokenStream`. The original body becomes a closure that receives the collector.
  #[allow(
    clippy::single_call_fn,
    reason = "the attribute entry point must sit in the crate root, and this method keeps the rewrite testable on its own"
  )]
  pub(crate) fn expand(self) -> Result<TokenStream> {
    let function = Item::parse(self.annotated)?;
    let mut settings = Settings::parse(self.arguments)?;
    if function.has_attribute(&HACK_ATTRIBUTE) {
      settings.set(Setting::ProcMacroHack);
    }
    let proc_macro_hack = settings.is_set(Setting::ProcMacroHack);
    if !(proc_macro_hack || settings.is_set(Setting::AllowNotMacro) || function.has_attribute(&MACRO_ATTRIBUTES)) {
      return Err(Error::new(Span::call_site(), NOT_A_MACRO));
    }

    let Item {
      attributes,
      signature,
      body,
    } = function;
    let Signature {
      head,
      inputs,
      collector,
      output,
      where_clause,
    } = Signature::parse(signature)?;
    Ok(quote! {
        #(#attributes)*
        #(#head)* #inputs -> ::proc_macro::TokenStream #(#where_clause)* {
            ::strict_proc_macro_error::entry_point(|#(#collector)*| -> #(#output)* #body, #proc_macro_hack)
        }
    })
  }
}

#[cfg(test)]
mod tests {
  use proc_macro2::Punct;
  use proc_macro2::Spacing;
  use proc_macro2::TokenStream;
  use quote::quote;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::NOT_A_MACRO;
  use crate::Expansion;

  /// The rewritten item as text, or the message of the rejection.
  type Rewrite = Result<String, String>;

  /// A failed comparison between an observed and an expected rewrite.
  type RewriteFailure = Box<ComparisonFailure<Rewrite, Rewrite>>;

  /// Applies the attribute with `arguments` to `annotated`.
  fn rewrite(arguments: TokenStream, annotated: TokenStream) -> Rewrite {
    let expansion = Expansion {
      arguments,
      annotated,
    };
    match expansion.expand() {
      Ok(rewritten) => Ok(rewritten.to_string()),
      Err(error) => Err(error.message),
    }
  }

  /// Checks that the attribute rewrites `annotated` into `expected`.
  fn ensure_rewrite(
    arguments: TokenStream,
    annotated: TokenStream,
    expected: &TokenStream,
    context: &'static str,
  ) -> Result<(), RewriteFailure> {
    ensure_eq(rewrite(arguments, annotated), Ok(expected.to_string()), context)
      .map(drop)
      .map_err(Box::new)
  }

  /// Checks that the attribute rejects `annotated` with `message`.
  fn ensure_rejection(arguments: TokenStream, annotated: TokenStream, message: &str, context: &'static str) -> Result<(), RewriteFailure> {
    ensure_eq(rewrite(arguments, annotated), Err(message.to_owned()), context)
      .map(drop)
      .map_err(Box::new)
  }

  /// Checks the rewrite of a function that starts with `head` and takes one compiler input.
  ///
  /// The rewritten function must keep `head` and the input, hand the collector to a closure
  /// around the body, and pass `proc_macro_hack` to the entry point.
  fn ensure_wrapped(
    arguments: TokenStream,
    head: &TokenStream,
    proc_macro_hack: bool,
    context: &'static str,
  ) -> Result<(), RewriteFailure> {
    ensure_rewrite(
      arguments,
      quote! {
          #head(input: TokenStream, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> { build(input, diagnostics) }
      },
      &quote! {
          #head(input: TokenStream) -> ::proc_macro::TokenStream {
              ::strict_proc_macro_error::entry_point(
                  |diagnostics: &mut Diagnostics| -> Result<TokenStream, Abort> { build(input, diagnostics) },
                  #proc_macro_hack
              )
          }
      },
      context,
    )
  }

  #[test]
  fn function_like_macro_body_runs_through_the_entry_point() -> Result<(), RewriteFailure> {
    ensure_wrapped(
      TokenStream::new(),
      &quote!(#[proc_macro] pub fn make),
      false,
      "the collector parameter must move into the closure and the compiler signature must remain",
    )
  }

  #[test]
  fn attribute_macro_keeps_both_compiler_inputs() -> Result<(), RewriteFailure> {
    ensure_rewrite(
      TokenStream::new(),
      quote! {
          /// Documented.
          #[proc_macro_attribute]
          pub fn mark(_: TokenStream, item: TokenStream, _diagnostics: &mut Diagnostics,) -> Result<TokenStream, Abort> {
              Ok(item)
          }
      },
      &quote! {
          /// Documented.
          #[proc_macro_attribute]
          pub fn mark(_: TokenStream, item: TokenStream) -> ::proc_macro::TokenStream {
              ::strict_proc_macro_error::entry_point(|_diagnostics: &mut Diagnostics| -> Result<TokenStream, Abort> { Ok(item) }, false)
          }
      },
      "only the trailing parameter is the collector, with or without a trailing comma",
    )
  }

  #[test]
  fn derive_macro_keeps_its_attribute_arguments() -> Result<(), RewriteFailure> {
    ensure_wrapped(
      TokenStream::new(),
      &quote!(#[proc_macro_derive(Shape, attributes(shape))] pub fn derive),
      false,
      "a derive macro must keep the names it registers",
    )
  }

  #[test]
  fn allowed_plain_function_keeps_generics_and_where_clause() -> Result<(), RewriteFailure> {
    ensure_rewrite(
      quote!(allow_not_macro,),
      quote! {
          fn helper<Mapper: Fn(u8) -> Vec<u8>>(mapper: Mapper, diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort>
          where
              Mapper: Copy,
          {
              build(mapper, diagnostics)
          }
      },
      &quote! {
          fn helper<Mapper: Fn(u8) -> Vec<u8>>(mapper: Mapper) -> ::proc_macro::TokenStream
          where
              Mapper: Copy,
          {
              ::strict_proc_macro_error::entry_point(
                  |diagnostics: &mut Diagnostics| -> Result<TokenStream, Abort> { build(mapper, diagnostics) },
                  false
              )
          }
      },
      "parentheses and arrows inside generic bounds must not be taken for the parameter list or the return type",
    )
  }

  #[test]
  fn hack_attribute_selects_the_hack_error_shape() -> Result<(), RewriteFailure> {
    ensure_wrapped(
      TokenStream::new(),
      &quote!(#[proc_macro_hack] pub fn value),
      true,
      "a function marked for proc-macro-hack is accepted and reports errors in the hack shape",
    )
  }

  #[test]
  fn hack_setting_selects_the_hack_error_shape() -> Result<(), RewriteFailure> {
    ensure_wrapped(
      quote!(proc_macro_hack),
      &quote!(fn value),
      true,
      "the proc_macro_hack setting implies allow_not_macro",
    )
  }

  #[test]
  fn plain_function_is_rejected_without_a_setting() -> Result<(), RewriteFailure> {
    ensure_rejection(
      TokenStream::new(),
      quote! {
          fn helper(diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> { build(diagnostics) }
      },
      NOT_A_MACRO,
      "a function that is no procedural macro needs allow_not_macro",
    )
  }

  #[test]
  fn unknown_setting_is_rejected_with_the_known_names() -> Result<(), RewriteFailure> {
    ensure_rejection(
      quote!(allow_not_macro, assert_unwind_safe),
      quote! {
          fn helper(diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> { build(diagnostics) }
      },
      "unknown setting `assert_unwind_safe`, expected one of `allow_not_macro`, `proc_macro_hack`",
      "an unknown setting must name every setting the attribute accepts",
    )
  }

  #[test]
  fn settings_must_be_identifiers_separated_by_commas() -> Result<(), RewriteFailure> {
    for (arguments, message) in [
      (quote!("allow_not_macro"), "expected identifier"),
      (quote!(allow_not_macro proc_macro_hack), "expected `,`"),
      (quote!(allow_not_macro; proc_macro_hack), "expected `,`"),
    ] {
      ensure_rejection(
        arguments,
        quote! {
            fn helper(diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> { build(diagnostics) }
        },
        message,
        "a malformed setting list must say which token it expected",
      )?;
    }
    Ok(())
  }

  #[test]
  fn items_that_are_no_functions_are_rejected() -> Result<(), RewriteFailure> {
    for annotated in [
      quote!(
        #[proc_macro]
        struct Unit;
      ),
      quote!(
        #[proc_macro]
        const LIMIT: u8 = { 1 };
      ),
      quote!(
        #[proc_macro]
        fn dangling
      ),
      quote!(;),
    ] {
      ensure_rejection(
        TokenStream::new(),
        annotated,
        "`#[proc_macro_error]` can be applied only to functions",
        "an item without a function signature and body cannot be rewritten",
      )?;
    }
    Ok(())
  }

  #[test]
  fn malformed_outer_attribute_is_rejected() -> Result<(), RewriteFailure> {
    let pound = Punct::new('#', Spacing::Alone);
    for annotated in [
      quote!(#pound fn make(diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> { build(diagnostics) }),
      quote!(#pound (proc_macro) fn make(diagnostics: &mut Diagnostics) -> Result<TokenStream, Abort> { build(diagnostics) }),
    ] {
      ensure_rejection(
        TokenStream::new(),
        annotated,
        "expected `[`",
        "a `#` that is not followed by a bracketed attribute must be reported",
      )?;
    }
    Ok(())
  }

  #[test]
  fn visibility_before_the_function_keyword_is_kept() -> Result<(), RewriteFailure> {
    ensure_wrapped(
      quote!(allow_not_macro),
      &quote!(pub(crate) fn helper),
      false,
      "a parenthesized visibility comes before `fn` and must not be taken for the parameter list",
    )
  }

  #[test]
  fn function_without_a_collector_parameter_is_rejected() -> Result<(), RewriteFailure> {
    ensure_rejection(
      TokenStream::new(),
      quote! {
          #[proc_macro]
          pub fn make() -> Result<TokenStream, Abort> { build() }
      },
      "expected a trailing `&mut Diagnostics` parameter",
      "the rewrite needs a parameter to hand the collector to",
    )
  }

  #[test]
  fn function_without_a_return_type_is_rejected() -> Result<(), RewriteFailure> {
    for after_parameters in [quote!(), quote!(=> Output), quote!(-= Output)] {
      ensure_rejection(
        TokenStream::new(),
        quote! {
            #[proc_macro]
            pub fn make(diagnostics: &mut Diagnostics) #after_parameters { build(diagnostics) }
        },
        "expected the return type `Result<TokenStream, Abort>`",
        "only `->` introduces the result type that the closure needs, so it must be written",
      )?;
    }
    Ok(())
  }
}
