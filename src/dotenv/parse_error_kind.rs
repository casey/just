use super::*;

#[derive(Debug, PartialEq, Snafu)]
pub(crate) enum ParseErrorKind {
  #[snafu(display("empty variable substitution"))]
  EmptySubstitution,
  #[snafu(display("expected `=`"))]
  ExpectedEquals,
  #[snafu(display("expected variable name"))]
  ExpectedKey,
  #[snafu(display("internal error: {message}"))]
  Internal { message: String },
  #[snafu(display("invalid escape sequence"))]
  InvalidEscapeSequence,
  #[snafu(display("invalid variable substitution"))]
  InvalidSubstitution,
  #[snafu(display("variable substitution recursion depth exceeded"))]
  SubstitutionDepthExceeded,
  #[snafu(display("unpaired carriage return"))]
  UnpairedCarriageReturn,
  #[snafu(display("unquoted whitespace"))]
  UnquotedWhitespace,
  #[snafu(display("unterminated quote"))]
  UnterminatedQuote,
}

impl ParseErrorKind {
  pub(crate) fn internal(message: impl Into<String>) -> Self {
    Self::Internal {
      message: message.into(),
    }
  }
}
