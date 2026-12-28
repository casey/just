use super::*;

#[derive(Debug, PartialEq, Clone)]
pub(crate) struct UnresolvedAlias {
  pub(crate) attributes: AttributeSet,
  pub(crate) name: Name,
  pub(crate) target: Namepath,
}

impl UnresolvedAlias {
  pub(crate) fn resolve(self, target: Arc<Recipe>) -> RecipeAlias {
    assert_eq!(self.target.last().lexeme(), target.name());

    Alias {
      attributes: self.attributes,
      name: self.name,
      path: self.target,
      target,
    }
  }
}

impl Keyed for UnresolvedAlias {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}

impl Display for UnresolvedAlias {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "alias {} := {}", self.name.lexeme(), self.target)
  }
}
