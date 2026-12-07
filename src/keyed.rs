use super::*;

pub(crate) trait Keyed {
  fn key(&self) -> &str;
}

impl<T: Keyed> Keyed for Arc<T> {
  fn key(&self) -> &str {
    self.as_ref().key()
  }
}

pub(crate) fn serialize<S, K>(keyed: &K, serializer: S) -> Result<S::Ok, S::Error>
where
  S: Serializer,
  K: Keyed,
{
  serializer.serialize_str(keyed.key())
}

#[allow(clippy::ref_option)]
pub(crate) fn serialize_option<S, K>(recipe: &Option<K>, serializer: S) -> Result<S::Ok, S::Error>
where
  S: Serializer,
  K: Keyed,
{
  match recipe {
    None => serializer.serialize_none(),
    Some(keyed) => serialize(keyed, serializer),
  }
}
