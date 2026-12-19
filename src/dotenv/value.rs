use super::*;

#[derive(Debug, Default)]
pub(crate) struct Value(pub(crate) Vec<Fragment>);

impl Value {
  pub(crate) fn new() -> Self {
    Self::default()
  }

  pub(crate) fn push(&mut self, c: char) {
    self.push_str(c.encode_utf8(&mut [0; 4]));
  }

  pub(crate) fn push_str(&mut self, s: &str) {
    if s.is_empty() {
      return;
    }

    if let Some(Fragment::Text(text)) = self.0.last_mut() {
      text.push_str(s);
    } else {
      self.0.push(Fragment::Text(s.into()));
    }
  }

  pub(crate) fn push_variable(&mut self, name: &str) {
    self.0.push(Fragment::Variable(name.into()));
  }
}

impl<'a> IntoIterator for &'a Value {
  type Item = &'a Fragment;
  type IntoIter = slice::Iter<'a, Fragment>;

  fn into_iter(self) -> Self::IntoIter {
    self.0.iter()
  }
}

impl IntoIterator for Value {
  type Item = Fragment;
  type IntoIter = vec::IntoIter<Fragment>;

  fn into_iter(self) -> Self::IntoIter {
    self.0.into_iter()
  }
}
