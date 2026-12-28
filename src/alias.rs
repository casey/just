use super::*;

/// An alias, e.g. `alias name := target`
#[derive(Debug, PartialEq, Clone, Serialize)]
pub(crate) struct Alias<T> {
  pub(crate) attributes: AttributeSet,
  pub(crate) name: Name,
  #[serde(rename = "target")]
  pub(crate) path: Namepath,
  #[serde(skip)]
  pub(crate) target: T,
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
