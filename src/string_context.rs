use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StringContext {
  pub(crate) kind: StringContextKind,
  pub(crate) name: Name,
}

impl StringContext {
  pub(crate) fn token(&self) -> &Token {
    &self.name.token
  }
}

impl Display for StringContext {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self.kind {
      StringContextKind::DotenvAttribute => write!(f, "used as a `[dotenv]` attribute path"),
      StringContextKind::EnvKey => write!(f, "used as `env` attribute name"),
      StringContextKind::Function => write!(f, "passed to `{}()`", self.name),
      StringContextKind::Setting => write!(f, "assigned to `{}` setting", self.name),
      StringContextKind::TimestampAttribute => {
        write!(f, "used as a `[timestamp]` attribute")
      }
      StringContextKind::WorkingDirectoryAttribute => {
        write!(f, "used as a `[working-directory]` attribute")
      }
    }
  }
}
