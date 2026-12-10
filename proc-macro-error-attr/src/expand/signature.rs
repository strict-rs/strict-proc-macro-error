//! Splits the function signature into the parts the rewrite replaces.

use proc_macro2::Delimiter;
use proc_macro2::Group;
use proc_macro2::Span;
use proc_macro2::TokenTree;

use super::parse::NOT_A_FUNCTION;
use crate::Error;
use crate::Result;

/// A run of tokens from the signature.
type Tokens = Vec<TokenTree>;

/// The signature of the annotated function.
pub(super) struct Signature {
  /// Everything before the parameter list: qualifiers, `fn`, the name and the generics.
  pub(super) head:         Tokens,
  /// The parameter list without the collector parameter.
  pub(super) inputs:       Group,
  /// The trailing parameter that receives the diagnostics collector.
  pub(super) collector:    Tokens,
  /// The declared return type.
  pub(super) output:       Tokens,
  /// The `where` clause, including its keyword.
  pub(super) where_clause: Tokens,
}

impl Signature {
  /// Splits the tokens between the outer attributes and the body.
  #[allow(
    clippy::single_call_fn,
    reason = "the rewrite splits the signature once, after the settings have accepted the function"
  )]
  pub(super) fn parse(tokens: Tokens) -> Result<Self> {
    let mut remaining = tokens.into_iter();
    let (head, parameters) = split_head(&mut remaining)?;
    let (output, where_clause) = split_output(remaining, parameters.span())?;
    let (inputs, collector) = split_collector(&parameters)?;
    Ok(Self {
      head,
      inputs,
      collector,
      output,
      where_clause,
    })
  }
}

/// Whether `token` is a comma.
fn is_comma(token: &TokenTree) -> bool {
  matches!(*token, TokenTree::Punct(ref punct) if punct.as_char() == ',')
}

/// Takes the tokens up to the parameter list, and the parameter list itself.
///
/// The parameter list is the first parenthesized group after `fn` that is outside angle
/// brackets. Generic bounds such as `Fn(u8) -> u8` contain both parentheses and a `>` that
/// closes nothing, so the scan counts angle brackets and skips the `>` of an arrow.
#[allow(
  clippy::single_call_fn,
  reason = "finding the parameter list needs angle-bracket bookkeeping that the other signature parts do not share"
)]
fn split_head(tokens: &mut impl Iterator<Item = TokenTree>) -> Result<(Tokens, Group)> {
  let mut head = Vec::new();
  let mut is_function = false;
  let mut angle_depth = 0_usize;
  let mut follows_dash = false;
  for token in tokens {
    match token {
      TokenTree::Group(parameters) if is_function && angle_depth == 0 && parameters.delimiter() == Delimiter::Parenthesis => {
        return Ok((head, parameters));
      }
      TokenTree::Punct(ref punct) => {
        angle_depth = match punct.as_char() {
          '<' => angle_depth.saturating_add(1),
          '>' if !follows_dash => angle_depth.saturating_sub(1),
          _ => angle_depth,
        };
        follows_dash = punct.as_char() == '-';
      }
      TokenTree::Ident(ref ident) => {
        is_function = is_function || *ident == "fn";
        follows_dash = false;
      }
      TokenTree::Group(_) | TokenTree::Literal(_) => follows_dash = false,
    }
    head.push(token);
  }
  Err(Error::new(Span::call_site(), NOT_A_FUNCTION))
}

/// Takes the return type and the `where` clause that follow the parameter list.
#[allow(
  clippy::single_call_fn,
  reason = "the return type is the only signature part that must exist for the closure to have a result type"
)]
fn split_output(mut tokens: impl Iterator<Item = TokenTree>, parameters: Span) -> Result<(Tokens, Tokens)> {
  let arrow = (tokens.next(), tokens.next());
  let has_arrow = matches!(
    arrow,
    (Some(TokenTree::Punct(ref dash)), Some(TokenTree::Punct(ref angle))) if dash.as_char() == '-' && angle.as_char() == '>'
  );
  if !has_arrow {
    return Err(Error::new(parameters, "expected the return type `Result<TokenStream, Abort>`"));
  }

  let mut output = Vec::new();
  let mut where_clause = Vec::new();
  for token in tokens {
    let starts_where = matches!(token, TokenTree::Ident(ref ident) if *ident == "where");
    if starts_where || !where_clause.is_empty() {
      where_clause.push(token);
    } else {
      output.push(token);
    }
  }
  Ok((output, where_clause))
}

/// Separates the trailing collector parameter from the parameters the compiler supplies.
///
/// The collector is everything after the last comma of the list. Its type therefore cannot
/// contain a comma of its own, which `&mut Diagnostics` never does.
#[allow(
  clippy::single_call_fn,
  reason = "the collector parameter moves into the closure while the other parameters stay on the function"
)]
fn split_collector(parameters: &Group) -> Result<(Group, Tokens)> {
  let mut inputs: Tokens = parameters.stream().into_iter().collect();
  if inputs.last().is_some_and(is_comma) {
    drop(inputs.pop());
  }

  let mut collector = Vec::new();
  while let Some(token) = inputs.pop() {
    if is_comma(&token) {
      break;
    }
    collector.push(token);
  }
  collector.reverse();
  if collector.is_empty() {
    return Err(Error::new(parameters.span(), "expected a trailing `&mut Diagnostics` parameter"));
  }

  let mut remaining = Group::new(Delimiter::Parenthesis, inputs.into_iter().collect());
  remaining.set_span(parameters.span());
  Ok((remaining, collector))
}
