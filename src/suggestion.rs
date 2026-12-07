use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Suggestion {
  pub(crate) name: String,
  pub(crate) target: Option<String>,
}

impl Display for Suggestion {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "Did you mean `{}`", self.name)?;
    if let Some(target) = &self.target {
      write!(f, ", an alias for `{target}`")?;
    }
    write!(f, "?")
  }
}
