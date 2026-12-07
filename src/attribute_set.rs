use super::*;

#[derive(Default, Debug, Clone)]
pub(crate) struct AttributeSet(BTreeMap<Attribute, (Name, Option<String>)>);

impl AttributeSet {
  pub(crate) fn len(&self) -> usize {
    self.0.len()
  }

  pub(crate) fn contains(&self, kind: AttributeKind) -> bool {
    self.0.keys().any(|attribute| attribute.kind() == kind)
  }

  pub(crate) fn is_enabled(&self) -> bool {
    let android = self.contains(AttributeKind::Android);
    let dragonfly = self.contains(AttributeKind::Dragonfly);
    let freebsd = self.contains(AttributeKind::Freebsd);
    let linux = self.contains(AttributeKind::Linux);
    let macos = self.contains(AttributeKind::Macos);
    let netbsd = self.contains(AttributeKind::Netbsd);
    let openbsd = self.contains(AttributeKind::Openbsd);
    let unix = self.contains(AttributeKind::Unix);
    let windows = self.contains(AttributeKind::Windows);

    (!windows
      && !linux
      && !macos
      && !openbsd
      && !freebsd
      && !dragonfly
      && !netbsd
      && !unix
      && !android)
      || (cfg!(target_os = "android") && android)
      || (cfg!(target_os = "dragonfly") && dragonfly)
      || (cfg!(target_os = "freebsd") && freebsd)
      || (cfg!(target_os = "linux") && linux)
      || (cfg!(target_os = "macos") && macos)
      || (cfg!(target_os = "netbsd") && netbsd)
      || (cfg!(target_os = "openbsd") && openbsd)
      || (cfg!(unix) && unix)
      || (cfg!(windows) && windows)
  }

  pub(crate) fn get(&self, kind: AttributeKind) -> Option<&Attribute> {
    self.0.keys().find(|attribute| attribute.kind() == kind)
  }

  pub(crate) fn groups(&self) -> Vec<StringLiteral> {
    self
      .0
      .keys()
      .filter_map(|attribute| {
        if let Attribute::Group(group) = attribute {
          Some(group.clone())
        } else {
          None
        }
      })
      .collect()
  }

  pub(crate) fn name(&self, attribute: &Attribute) -> &Name {
    &self.0[attribute].0
  }

  pub(crate) fn new() -> Self {
    Self::default()
  }

  pub(crate) fn private(&self) -> bool {
    self.contains(AttributeKind::Private)
  }

  pub(crate) fn iter(&self) -> btree_map::Keys<'_, Attribute, (Name, Option<String>)> {
    self.0.keys()
  }

  pub(crate) fn items(&self) -> btree_map::Iter<Attribute, (Name, Option<String>)> {
    self.0.iter()
  }

  pub(crate) fn into_items(self) -> btree_map::IntoIter<Attribute, (Name, Option<String>)> {
    self.0.into_iter()
  }

  pub(crate) fn ensure_valid_attributes(
    &self,
    item_kind: ItemKind,
    item_token: &Token,
  ) -> Result<(), CompileError> {
    let valid = match item_kind {
      ItemKind::Alias | ItemKind::Assignment => [AttributeKind::Private].as_slice(),
      ItemKind::Comment | ItemKind::Newline => unreachable!(),
      ItemKind::Function | ItemKind::Import | ItemKind::Setting | ItemKind::Unexport => &[],
      ItemKind::Module => &[
        AttributeKind::Doc,
        AttributeKind::Group,
        AttributeKind::Private,
      ],
      ItemKind::Recipe => return Ok(()),
    };

    for attribute in self.0.keys() {
      let kind = attribute.kind();
      if !kind.is_enabler() && !valid.contains(&kind) {
        return Err(item_token.error(CompileErrorKind::InvalidAttribute {
          item_kind,
          item_name: item_token.lexeme().into(),
          attribute: Box::new(attribute.clone()),
        }));
      }
    }
    Ok(())
  }
}

impl PartialEq for AttributeSet {
  fn eq(&self, other: &Self) -> bool {
    self.0.keys().eq(other.0.keys())
  }
}

impl Serialize for AttributeSet {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.collect_seq(self.0.keys())
  }
}

impl FromIterator<(Attribute, (Name, Option<String>))> for AttributeSet {
  fn from_iter<T: IntoIterator<Item = (Attribute, (Name, Option<String>))>>(iter: T) -> Self {
    Self(iter.into_iter().collect())
  }
}

impl<'a> IntoIterator for &'a AttributeSet {
  type Item = &'a Attribute;

  type IntoIter = btree_map::Keys<'a, Attribute, (Name, Option<String>)>;

  fn into_iter(self) -> Self::IntoIter {
    self.0.keys()
  }
}

impl IntoIterator for AttributeSet {
  type Item = Attribute;

  type IntoIter = btree_map::IntoKeys<Attribute, (Name, Option<String>)>;

  fn into_iter(self) -> Self::IntoIter {
    self.0.into_keys()
  }
}
