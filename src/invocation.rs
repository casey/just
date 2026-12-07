use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Invocation<'a> {
  pub(crate) arguments: Vec<Value>,
  pub(crate) recipe: &'a Recipe,
}
