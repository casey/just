use super::*;

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct DependencyArgument {
  pub(crate) expression: Expression,
  pub(crate) starred: bool,
}

impl Display for DependencyArgument {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    if self.starred {
      write!(f, "*")?;
    }
    write!(f, "{}", self.expression)
  }
}
