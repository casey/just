use super::*;

/// A binding of `name` to `value`
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Binding<V = Value> {
  #[serde(skip)]
  pub(crate) attributes: AttributeSet,
  pub(crate) eager: bool,
  pub(crate) export: bool,
  #[serde(skip)]
  pub(crate) file_depth: u32,
  pub(crate) name: Name,
  #[serde(skip)]
  pub(crate) number: Number,
  #[serde(skip)]
  pub(crate) prelude: bool,
  pub(crate) private: bool,
  pub(crate) value: V,
}

impl<V> Keyed for Binding<V> {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}
