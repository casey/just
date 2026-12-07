use super::*;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FunctionDefinition {
  pub(crate) attributes: AttributeSet,
  pub(crate) body: Expression,
  pub(crate) name: Name,
  pub(crate) parameters: Vec<(Name, Number)>,
}

impl Keyed for FunctionDefinition {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}
