use super::*;

pub(crate) struct Lex {
  pub(crate) dropped_comment: Option<Token>,
  pub(crate) tokens: Vec<Token>,
}
