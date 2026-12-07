use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Ord, PartialOrd)]
pub(crate) struct Namepath(Vec<Name>);

impl Namepath {
  pub(crate) fn join(&self, name: Name) -> Self {
    Self(self.0.iter().cloned().chain(iter::once(name)).collect())
  }

  pub(crate) fn push(&mut self, name: Name) {
    self.0.push(name);
  }

  pub(crate) fn last(&self) -> &Name {
    self.0.last().unwrap()
  }

  pub(crate) fn split_last(&self) -> (&Name, &[Name]) {
    self.0.split_last().unwrap()
  }

  pub(crate) fn iter(&self) -> slice::Iter<'_, Name> {
    self.0.iter()
  }

  pub(crate) fn components(&self) -> usize {
    self.0.len()
  }
}

impl Display for Namepath {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, name) in self.0.iter().enumerate() {
      if i > 0 {
        write!(f, "::")?;
      }
      write!(f, "{name}")?;
    }
    Ok(())
  }
}

impl From<Name> for Namepath {
  fn from(name: Name) -> Self {
    Self(vec![name])
  }
}

impl Serialize for Namepath {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_str(&format!("{self}"))
  }
}
