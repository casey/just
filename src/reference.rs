use super::*;

pub(crate) enum Reference<'expression> {
  Call {
    name: &'expression Name,
    arguments: usize,
  },
  Variable(&'expression Name),
}
