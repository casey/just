use super::*;

/// An assignment, e.g `foo := bar`
pub(crate) type Assignment = Binding<Expression>;

impl Display for Assignment {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    if self.eager {
      write!(f, "eager ")?;
    }

    if self.export {
      write!(f, "export ")?;
    }

    write!(f, "{} := {}", self.name, self.value)
  }
}
