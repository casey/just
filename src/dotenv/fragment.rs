use super::*;

#[derive(Debug)]
pub(crate) enum Fragment {
  Text(String),
  Variable(String),
}
