use super::*;

#[derive(Debug)]
pub(crate) struct Assignment<'a> {
  pub(crate) key: &'a str,
  pub(crate) value: Value,
}
