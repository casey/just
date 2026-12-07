use {super::*, std::collections::btree_map};

#[derive(Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct Table<V: Keyed> {
  map: BTreeMap<String, V>,
}

impl<V: Keyed> Table<V> {
  pub(crate) fn new() -> Self {
    Self {
      map: BTreeMap::new(),
    }
  }

  pub(crate) fn insert(&mut self, value: V) {
    self.map.insert(value.key().into(), value);
  }

  pub(crate) fn len(&self) -> usize {
    self.map.len()
  }

  pub(crate) fn get(&self, key: &str) -> Option<&V> {
    self.map.get(key)
  }

  pub(crate) fn get_mut(&mut self, key: &str) -> Option<&mut V> {
    self.map.get_mut(key)
  }

  pub(crate) fn into_values(self) -> btree_map::IntoValues<String, V> {
    self.map.into_values()
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.map.is_empty()
  }

  pub(crate) fn values(&self) -> btree_map::Values<String, V> {
    self.map.values()
  }

  pub(crate) fn values_mut(&mut self) -> btree_map::ValuesMut<String, V> {
    self.map.values_mut()
  }

  pub(crate) fn contains_key(&self, key: &str) -> bool {
    self.map.contains_key(key)
  }

  pub(crate) fn keys(&self) -> impl Iterator<Item = &str> {
    self.map.keys().map(String::as_str)
  }

  pub(crate) fn iter(&self) -> btree_map::Iter<String, V> {
    self.map.iter()
  }

  pub(crate) fn pop(&mut self) -> Option<V> {
    self.map.pop_first().map(|(_key, value)| value)
  }

  pub(crate) fn remove(&mut self, key: &str) -> Option<V> {
    self.map.remove(key)
  }
}

impl<V: Keyed> Default for Table<V> {
  fn default() -> Self {
    Self::new()
  }
}

impl<V: Keyed> FromIterator<V> for Table<V> {
  fn from_iter<I: IntoIterator<Item = V>>(iter: I) -> Self {
    Self {
      map: iter
        .into_iter()
        .map(|value| (value.key().into(), value))
        .collect(),
    }
  }
}

impl<V: Keyed> Index<&str> for Table<V> {
  type Output = V;

  #[inline]
  fn index(&self, key: &str) -> &V {
    self.map.get(key).expect("no entry found for key")
  }
}

impl<V: Keyed> IntoIterator for Table<V> {
  type IntoIter = btree_map::IntoIter<String, V>;
  type Item = (String, V);

  fn into_iter(self) -> btree_map::IntoIter<String, V> {
    self.map.into_iter()
  }
}

impl<'table, V: Keyed> IntoIterator for &'table Table<V> {
  type IntoIter = btree_map::Iter<'table, String, V>;
  type Item = (&'table String, &'table V);

  fn into_iter(self) -> btree_map::Iter<'table, String, V> {
    self.map.iter()
  }
}
