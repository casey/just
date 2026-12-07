use super::*;

pub(crate) struct ArgAttribute {
  pub(crate) flag: bool,
  pub(crate) long: Option<String>,
  pub(crate) max: Option<(Name, u64)>,
  pub(crate) min: Option<(Name, u64)>,
  pub(crate) multiple: bool,
  pub(crate) name: Token,
  pub(crate) short: Option<char>,
  pub(crate) value: Option<Expression>,
}
