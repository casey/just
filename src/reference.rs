use super::*;

pub(crate) enum Reference<'a> {
  Call { name: &'a Name, arguments: usize },
  Variable(&'a Name),
}
