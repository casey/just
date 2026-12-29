use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct ParseError {
  pub(crate) column: usize,
  pub(crate) kind: ParseErrorKind,
  pub(crate) line: usize,
  pub(crate) text: String,
}

impl ParseError {
  pub(crate) fn fmt_context(&self, f: &mut Formatter, color: Color, context: bool) -> fmt::Result {
    let mut text = String::new();
    let mut column = 0;
    let mut width = 0;

    for (i, c) in self.text.char_indices() {
      let c = if context { c } else { '*' };

      let character_width = match c {
        '\t' => {
          text.push_str("    ");
          4
        }
        '\r' => 0,
        _ => {
          text.push(c);
          UnicodeWidthChar::width(c).unwrap_or(0)
        }
      };

      if i < self.column {
        column += character_width;
      } else if i == self.column {
        width = character_width;
      }
    }

    let number = self.line.ordinal().to_string();
    let indent = number.len();
    let bar = color.context().paint("│");
    let blank = "";

    writeln!(f, "{blank:indent$} {bar}")?;

    writeln!(
      f,
      "{} {text}",
      color.context().paint(&format!("{number} │")),
    )?;

    write!(
      f,
      "{blank:indent$} {bar} {blank:column$}{}{blank:^<width$}{}",
      color.prefix(),
      color.suffix(),
      width = width.max(1),
    )
  }

  pub(crate) fn new(text: &str, index: usize, kind: ParseErrorKind) -> Self {
    let start = text[..index].rfind('\n').map_or(0, |newline| newline + 1);

    let end = text[index..]
      .find(['\n', '\r'])
      .map_or(text.len(), |end| index + end);

    Self {
      column: index - start,
      kind,
      line: text[..start].matches('\n').count(),
      text: text[start..end].into(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fmt_context() {
    struct Wrapper(ParseError, bool);

    impl Display for Wrapper {
      fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.fmt_context(f, Color::never(), self.1)
      }
    }

    #[track_caller]
    fn case(text: &str, index: usize, context: bool, expected: &str) {
      assert_eq!(
        Wrapper(
          ParseError::new(text, index, ParseErrorKind::UnquotedWhitespace),
          context,
        )
        .to_string(),
        unindent(expected),
      );
    }

    case(
      "A=b\tc",
      4,
      true,
      "
          │
        1 │ A=b    c
          │        ^",
    );
    case(
      "A=b\tc",
      4,
      false,
      "
          │
        1 │ *****
          │     ^",
    );
    case(
      "A=b\tc",
      3,
      true,
      "
          │
        1 │ A=b    c
          │    ^^^^",
    );
    case(
      "A=\"b\rc\" d",
      8,
      true,
      "
          │
        1 │ A=\"bc\" d
          │        ^",
    );
  }
}
