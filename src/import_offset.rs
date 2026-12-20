#[expect(clippy::arbitrary_source_item_ordering)]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct ImportOffset {
  pub(crate) offset: usize,
  pub(crate) index: usize,
}
