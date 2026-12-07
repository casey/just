use super::*;

/// A name. This is just a `Token` of kind `Identifier`, but we give it its own
/// type for clarity.
#[derive(Debug, Clone, PartialEq, Eq, Ord, PartialOrd)]
pub(crate) struct Name {
  pub(crate) token: Token,
}

impl Name {
  pub(crate) fn from_identifier(token: Token) -> Self {
    assert_eq!(token.kind, TokenKind::Identifier);
    Self { token }
  }
}

impl Deref for Name {
  type Target = Token;

  fn deref(&self) -> &Self::Target {
    &self.token
  }
}

impl Display for Name {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    f.pad(self.lexeme())
  }
}

impl Keyed for Name {
  fn key(&self) -> &str {
    self.lexeme()
  }
}

impl Serialize for Name {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_str(self.lexeme())
  }
}
