use super::*;

#[derive(Debug, Clone)]
pub(crate) struct Set {
  pub(crate) attributes: AttributeSet,
  pub(crate) name: Name,
  pub(crate) value: Setting,
}

impl Keyed for Set {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}

impl Display for Set {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    if self.value.is_default() {
      write!(f, "set {}", self.name)
    } else {
      write!(f, "set {} := {}", self.name, self.value)
    }
  }
}
