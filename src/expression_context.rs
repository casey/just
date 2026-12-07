use super::*;

#[derive(Default)]
pub(crate) struct ExpressionContext<'a> {
  bindings: HashMap<&'a str, Number>,
}

impl ExpressionContext<'_> {
  pub(crate) fn new() -> Self {
    Self::default()
  }

  pub(crate) fn lookup(&self, name: &str) -> Option<Number> {
    self.bindings.get(name).copied()
  }
}

impl<'a> From<&'a [(Name, Number)]> for ExpressionContext<'a> {
  fn from(parameters: &'a [(Name, Number)]) -> Self {
    Self {
      bindings: parameters
        .iter()
        .map(|(name, number)| (name.lexeme(), *number))
        .collect(),
    }
  }
}

impl<'a> From<&'a [Parameter]> for ExpressionContext<'a> {
  fn from(parameters: &'a [Parameter]) -> Self {
    Self {
      bindings: parameters
        .iter()
        .map(|parameter| (parameter.name.lexeme(), parameter.number))
        .collect(),
    }
  }
}
