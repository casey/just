use super::*;

#[derive(Debug, PartialEq, Snafu)]
pub(crate) enum ParseError {
  #[snafu(display("`\\` is reserved, use `/` to separate path components"))]
  Backslash,
  #[snafu(display("`.` after `*`"))]
  CurrentDirectory,
  #[snafu(display("empty path component after `*/`"))]
  EmptyComponent,
  #[snafu(display("internal error: {message}"))]
  Internal { message: String },
  #[snafu(display("`..` after `*`"))]
  ParentDirectory,
  #[snafu(display("`**` is reserved"))]
  Recursive,
  #[snafu(display("`{character}` is reserved"))]
  Reserved { character: char },
}

impl ParseError {
  pub(crate) fn internal(message: impl Into<String>) -> Self {
    Self::Internal {
      message: message.into(),
    }
  }
}
