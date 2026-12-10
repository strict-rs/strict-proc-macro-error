//! Splits the annotated item into attributes, signature and body.

use proc_macro2::Delimiter;
use proc_macro2::Group;
use proc_macro2::Ident;
use proc_macro2::Span;
use proc_macro2::TokenStream;
use proc_macro2::TokenTree;
use quote::ToTokens;

use crate::Error;
use crate::Result;

/// The message for an item that has no function signature or no body.
pub(super) const NOT_A_FUNCTION: &str = "`#[proc_macro_error]` can be applied only to functions";

/// The annotated item, split where the rewrite needs to cut it.
pub(super) struct Item {
  /// The outer attributes in source order.
  pub(super) attributes: Vec<Attribute>,
  /// Every token between the attributes and the body.
  pub(super) signature:  Vec<TokenTree>,
  /// The braced function body.
  pub(super) body:       Group,
}

impl Item {
  /// Splits `input` at its outer attributes and its first braced group.
  ///
  /// Only the signature is examined. The body stays one unparsed group, which keeps the
  /// attribute cheap on large functions.
  #[allow(
    clippy::single_call_fn,
    reason = "the split of an item into attributes, signature and body belongs to this module, and the rewrite is its only caller"
  )]
  pub(super) fn parse(input: TokenStream) -> Result<Self> {
    let mut tokens = input.into_iter().peekable();
    let mut attributes = Vec::new();
    while let Some(pound) = tokens.next_if(|token| matches!(*token, TokenTree::Punct(ref punct) if punct.as_char() == '#')) {
      attributes.push(Attribute::parse(pound, tokens.next())?);
    }

    let mut signature = Vec::new();
    for token in tokens {
      match token {
        TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
          return Ok(Self {
            attributes,
            signature,
            body,
          });
        }
        other @ (TokenTree::Group(_) | TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_)) => signature.push(other),
      }
    }
    Err(Error::new(Span::call_site(), NOT_A_FUNCTION))
  }

  /// Whether an outer attribute is named by one of `names`.
  pub(super) fn has_attribute(&self, names: &[&str]) -> bool {
    self.attributes.iter().any(|attribute| {
      attribute
        .path
        .as_ref()
        .is_some_and(|path| names.iter().any(|name| path == name))
    })
  }
}

/// One outer attribute of the annotated item.
pub(super) struct Attribute {
  /// The leading `#`.
  pound: TokenTree,
  /// The bracketed content.
  group: Group,
  /// The first identifier inside the brackets.
  path:  Option<Ident>,
}

impl Attribute {
  /// Builds the attribute that starts with `pound` from the token that follows it.
  #[allow(
    clippy::single_call_fn,
    reason = "reading one attribute is a separate grammar rule from the loop that collects the attributes"
  )]
  fn parse(pound: TokenTree, bracketed: Option<TokenTree>) -> Result<Self> {
    match bracketed {
      Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket => {
        let path = group.stream().into_iter().next().and_then(|first| match first {
          TokenTree::Ident(ident) => Some(ident),
          TokenTree::Group(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => None,
        });
        Ok(Self {
          pound,
          group,
          path,
        })
      }
      other => Err(Error::new(
        other.as_ref().map_or_else(Span::call_site, TokenTree::span),
        "expected `[`",
      )),
    }
  }
}

impl ToTokens for Attribute {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    self.pound.to_tokens(tokens);
    self.group.to_tokens(tokens);
  }
}
