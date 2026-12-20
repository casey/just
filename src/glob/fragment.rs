#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Fragment {
  Literal(String),
  Star,
}
