//! Reads the options passed to the attribute.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use proc_macro2::TokenTree;

use crate::Error;
use crate::Result;

/// One option of the attribute.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Setting {
  /// Accept a function that is not a procedural macro.
  AllowNotMacro,
  /// Report errors in the expression shape that `proc-macro-hack` expects.
  ProcMacroHack,
}

/// Every setting with the name that selects it.
const NAMED: [(&str, Setting); 2] = [
  ("allow_not_macro", Setting::AllowNotMacro),
  ("proc_macro_hack", Setting::ProcMacroHack),
];

impl Setting {
  /// Looks up the setting that `ident` names.
  #[allow(
    clippy::single_call_fn,
    reason = "the lookup owns the unknown-setting message, which lists every accepted name"
  )]
  fn named(ident: &Ident) -> Result<Self> {
    NAMED
      .iter()
      .find(|&&(name, _)| *ident == name)
      .map(|&(_, setting)| setting)
      .ok_or_else(|| {
        let expected = NAMED
          .iter()
          .map(|&(name, _)| format!("`{name}`"))
          .collect::<Vec<_>>()
          .join(", ");
        Error::new(ident.span(), format!("unknown setting `{ident}`, expected one of {expected}"))
      })
  }
}

/// The options in effect for one use of the attribute.
pub(super) struct Settings(Vec<Setting>);

impl Settings {
  /// Reads a comma-separated list of setting names.
  ///
  /// An empty list and a trailing comma are both accepted.
  #[allow(
    clippy::single_call_fn,
    reason = "the attribute has one argument list, and its grammar and messages stay next to the setting names"
  )]
  pub(super) fn parse(arguments: TokenStream) -> Result<Self> {
    let mut tokens = arguments.into_iter();
    let mut settings = Self(Vec::new());
    loop {
      match tokens.next() {
        Some(TokenTree::Ident(ident)) => settings.0.push(Setting::named(&ident)?),
        Some(other @ (TokenTree::Group(_) | TokenTree::Punct(_) | TokenTree::Literal(_))) => {
          return Err(Error::new(other.span(), "expected identifier"));
        }
        None => return Ok(settings),
      }

      match tokens.next() {
        Some(TokenTree::Punct(punct)) if punct.as_char() == ',' => {}
        Some(other) => return Err(Error::new(other.span(), "expected `,`")),
        None => return Ok(settings),
      }
    }
  }

  /// Whether `setting` is in effect.
  pub(super) fn is_set(&self, setting: Setting) -> bool {
    self.0.contains(&setting)
  }

  /// Puts `setting` into effect.
  pub(super) fn set(&mut self, setting: Setting) {
    self.0.push(setting);
  }
}
