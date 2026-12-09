use super::*;

/// An alias, e.g. `alias name := target`
#[derive(Debug, PartialEq, Clone, Serialize)]
pub(crate) struct Alias<T = Namepath> {
  pub(crate) attributes: AttributeSet,
  pub(crate) name: Name,
  #[serde(bound(serialize = "T: Keyed"), serialize_with = "keyed::serialize")]
  pub(crate) target: T,
}

impl Alias {
  pub(crate) fn resolve(self, target: Arc<Recipe>) -> RecipeAlias {
    assert_eq!(self.target.last().lexeme(), target.name());

    Alias {
      attributes: self.attributes,
      name: self.name,
      target,
    }
  }
}

impl<T> Alias<T> {
  pub(crate) fn is_public(&self) -> bool {
    !self.name.lexeme().starts_with('_') && !self.attributes.private()
  }

  pub(crate) fn is_visible(&self, config: &Config) -> bool {
    config.include_private || self.is_public()
  }
}

impl<T> Keyed for Alias<T> {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}

impl Display for Alias {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "alias {} := {}", self.name.lexeme(), self.target)
  }
}

impl Display for RecipeAlias {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(
      f,
      "alias {} := {}",
      self.name.lexeme(),
      self.target.recipe_path()
    )
  }
}
