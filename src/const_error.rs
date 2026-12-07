use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ConstError {
  Backtick(Token),
  FunctionCall(Name),
  Variable(Name),
}

impl ConstError {
  pub(crate) fn context(&self) -> &Token {
    match self {
      Self::Backtick(token) => token,
      Self::FunctionCall(name) | Self::Variable(name) => &name.token,
    }
  }
}

impl Display for ConstError {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Backtick(_) => write!(f, "cannot call backticks in const context"),
      Self::FunctionCall(_) => write!(f, "cannot call functions in const context"),
      Self::Variable(name) => write!(
        f,
        "cannot access non-const variable `{name}` in const context"
      ),
    }
  }
}
