use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct Disabled {
  pub(crate) modules: BTreeSet<Modulepath>,
  pub(crate) name: Name,
}

impl Keyed for Disabled {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}
