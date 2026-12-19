use super::*;

#[derive(Debug)]
pub(crate) enum Fragment {
  Text(String),
  Variable {
    default: Option<Value>,
    name: String,
  },
}
