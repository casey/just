use super::*;

type ParseResult<T = ()> = Result<T, ParseError>;

pub(crate) struct Parser<'a> {
  depth: usize,
  index: usize,
  text: &'a str,
}

impl<'a> Parser<'a> {
  fn accept(&mut self, c: char) -> bool {
    if self.next() == Some(c) {
      self.advance();
      true
    } else {
      false
    }
  }

  fn accept_any(&mut self, s: &str) -> bool {
    if let Some(c) = self.next()
      && s.contains(c)
    {
      self.advance();
      true
    } else {
      false
    }
  }

  fn accept_key_start(&mut self) -> bool {
    if matches!(self.next(), Some('A'..='Z' | 'a'..='z' | '_')) {
      self.advance();
      true
    } else {
      false
    }
  }

  fn accept_str(&mut self, s: &str) -> bool {
    if self.next_are(s) {
      self.index += s.len();
      true
    } else {
      false
    }
  }

  fn accept_while(&mut self, predicate: fn(char) -> bool) {
    while let Some(next) = self.next() {
      if !predicate(next) {
        break;
      }
      self.advance();
    }
  }

  fn accept_whitespace(&mut self) {
    while self.accept_any(" \t") {}
  }

  fn advance(&mut self) {
    if let Some(next) = self.next() {
      self.index += next.len_utf8();
    }
  }

  fn error(&self, kind: ParseErrorKind) -> ParseError {
    ParseError::new(self.text, self.index, kind)
  }

  fn new(text: &'a str) -> Self {
    Self {
      depth: 0,
      index: 0,
      text,
    }
  }

  fn next(&self) -> Option<char> {
    self.rest().chars().next()
  }

  fn next_are(&self, s: &str) -> bool {
    self.rest().starts_with(s)
  }

  fn next_is(&self, c: char) -> bool {
    self.next().is_some_and(|next| next == c)
  }

  pub(crate) fn parse(text: &'a str) -> ParseResult<Vec<Assignment<'a>>> {
    Self::new(text).parse_file()
  }

  fn parse_assignment(&mut self) -> ParseResult<Assignment<'a>> {
    if let Some(rest) = self.rest().strip_prefix("export")
      && let Some(next) = rest.chars().next()
      && matches!(next, ' ' | '\t')
    {
      self.presume_str("export")?;
      self.accept_whitespace();
    }

    let key = self.parse_key()?;

    self.accept_whitespace();

    if !self.accept('=') {
      return Err(self.error(ParseErrorKind::ExpectedEquals));
    }

    self.accept_whitespace();

    let value = if self.next_is('#') {
      Value::default()
    } else {
      self.parse_value()?
    };

    Ok(Assignment { key, value })
  }

  fn parse_braced_substitution(&mut self, value: &mut Value) -> ParseResult {
    self.presume_str("${")?;

    let start = self.index;

    if self.accept_key_start() {
      self.accept_while(|next| matches!(next, 'A'..='Z' | 'a'..='z' | '0'..='9' | '_' | '.'));
    }

    let name = &self.text[start..self.index];

    if name.is_empty() {
      return Err(self.error(if self.next_is('}') {
        ParseErrorKind::EmptySubstitution
      } else {
        ParseErrorKind::InvalidSubstitution
      }));
    }

    let default = if self.accept_str(":-") {
      Some(self.parse_default()?)
    } else {
      None
    };

    if !self.accept('}') {
      return Err(self.error(ParseErrorKind::InvalidSubstitution));
    }

    value.push_variable_with_default(name, default);

    Ok(())
  }

  fn parse_default(&mut self) -> ParseResult<Value> {
    if self.depth == RECURSION_LIMIT {
      return Err(self.error(ParseErrorKind::SubstitutionDepthExceeded));
    }

    self.depth += 1;

    let mut value = Value::new();

    while let Some(next) = self.next() {
      match next {
        '\n' | '\r' | '"' | '\'' | '}' => break,
        '$' => self.parse_substitution(&mut value)?,
        '\\' => {
          if self.accept_str("\\}") {
            value.push('}');
          } else {
            value.push(self.parse_escape()?);
          }
        }
        _ => {
          value.push(next);
          self.advance();
        }
      }
    }

    self.depth -= 1;

    Ok(value)
  }

  fn parse_double_quote(&mut self, value: &mut Value) -> ParseResult {
    let index = self.index;

    self.presume('"')?;

    loop {
      let next = self
        .next()
        .ok_or_else(|| ParseError::new(self.text, index, ParseErrorKind::UnterminatedQuote))?;

      match next {
        '"' => {
          self.presume('"')?;
          return Ok(());
        }
        '$' => self.parse_substitution(value)?,
        '\\' => value.push(self.parse_escape()?),
        _ => {
          value.push(next);
          self.advance();
        }
      }
    }
  }

  fn parse_eol(&mut self) -> ParseResult {
    let index = self.index;

    self.accept_whitespace();

    if self.accept('#') {
      self.accept_while(|next| !matches!(next, '\r' | '\n'));
    }

    let Some(next) = self.next() else {
      return Ok(());
    };

    match next {
      '\n' => self.presume('\n')?,
      '\r' => {
        if !self.accept_str("\r\n") {
          return Err(self.error(ParseErrorKind::UnpairedCarriageReturn));
        }
      }
      _ => {
        return Err(ParseError::new(
          self.text,
          index,
          ParseErrorKind::UnquotedWhitespace,
        ));
      }
    }

    Ok(())
  }

  fn parse_escape(&mut self) -> ParseResult<char> {
    let index = self.index;

    self.presume('\\')?;

    let error = || ParseError::new(self.text, index, ParseErrorKind::InvalidEscapeSequence);

    let Some(next) = self.next() else {
      return Err(error());
    };

    let c = match next {
      ' ' | '"' | '$' | '\'' | '\\' => next,
      'n' => '\n',
      _ => {
        return Err(error());
      }
    };

    self.advance();

    Ok(c)
  }

  fn parse_file(mut self) -> ParseResult<Vec<Assignment<'a>>> {
    self.accept('\u{feff}');

    let mut assignments = Vec::new();

    while self.index < self.text.len() {
      if let Some(assignment) = self.parse_line()? {
        assignments.push(assignment);
      }
    }

    Ok(assignments)
  }

  fn parse_key(&mut self) -> ParseResult<&'a str> {
    let start = self.index;

    if !self.accept_key_start() {
      return Err(self.error(ParseErrorKind::ExpectedKey));
    }

    self.accept_while(|next| matches!(next, 'A'..='Z' | 'a'..='z' | '0'..='9' | '_' | '.'));

    Ok(&self.text[start..self.index])
  }

  fn parse_line(&mut self) -> ParseResult<Option<Assignment<'a>>> {
    self.accept_whitespace();

    let assignment = if let Some(next) = self.next()
      && !matches!(next, '#' | '\n' | '\r')
    {
      Some(self.parse_assignment()?)
    } else {
      None
    };

    self.parse_eol()?;

    Ok(assignment)
  }

  fn parse_single_quote(&mut self, value: &mut Value) -> ParseResult {
    let index = self.index;

    self.presume('\'')?;

    let start = self.index;

    loop {
      let next = self
        .next()
        .ok_or_else(|| ParseError::new(self.text, index, ParseErrorKind::UnterminatedQuote))?;

      if next == '\'' {
        value.push_str(&self.text[start..self.index]);
        self.presume('\'')?;
        return Ok(());
      }

      self.advance();
    }
  }

  fn parse_substitution(&mut self, value: &mut Value) -> ParseResult {
    if self.next_are("${") {
      self.parse_braced_substitution(value)
    } else {
      self.parse_unbraced_substitution(value)
    }
  }

  fn parse_unbraced_substitution(&mut self, value: &mut Value) -> ParseResult {
    self.presume('$')?;

    let start = self.index;

    if self.accept_key_start() {
      self.accept_while(|next| matches!(next, 'A'..='Z' | 'a'..='z' | '0'..='9' | '_'));
    }

    let name = &self.text[start..self.index];

    if name.is_empty() {
      return Err(self.error(ParseErrorKind::InvalidSubstitution));
    }

    value.push_variable(name);

    Ok(())
  }

  fn parse_value(&mut self) -> ParseResult<Value> {
    let mut value = Value::new();

    while let Some(next) = self.next() {
      match next {
        ' ' | '\n' | '\r' | '\t' => break,
        '"' => self.parse_double_quote(&mut value)?,
        '$' => self.parse_substitution(&mut value)?,
        '\'' => self.parse_single_quote(&mut value)?,
        '\\' => value.push(self.parse_escape()?),
        _ => {
          value.push(next);
          self.advance();
        }
      }
    }

    Ok(value)
  }

  fn presume(&mut self, c: char) -> ParseResult {
    if self.next_is(c) {
      self.advance();
      Ok(())
    } else {
      Err(self.error(ParseErrorKind::internal(format!("expected `{c}`"))))
    }
  }

  fn presume_str(&mut self, s: &'a str) -> ParseResult {
    if self.accept_str(s) {
      Ok(())
    } else {
      Err(self.error(ParseErrorKind::internal(format!("expected `{s}`"))))
    }
  }

  fn rest(&self) -> &'a str {
    &self.text[self.index..]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  struct Case {
    text: String,
    variables: BTreeMap<String, String>,
  }

  #[derive(Default)]
  struct Test {
    cases: Vec<Case>,
    errors: Vec<Error>,
  }

  struct Error {
    message: String,
    text: String,
  }

  impl Test {
    fn new() -> Self {
      Self::default()
    }

    fn case(mut self, text: &str, variables: &[(&str, &str)]) -> Self {
      self.cases.push(Case {
        text: text.into(),
        variables: variables
          .iter()
          .copied()
          .map(|(key, value)| (key.into(), value.into()))
          .collect(),
      });
      self
    }

    fn error(mut self, text: &str, message: &str) -> Self {
      self.errors.push(Error {
        text: unindent(text),
        message: unindent(message),
      });
      self
    }

    fn run(self) {
      let mut failures = 0;

      for case in self.cases {
        let assignments = match Parser::parse(&case.text) {
          Ok(assignments) => assignments,
          Err(err) => {
            eprintln!("failed to parse test case:\n\n{}", message(&err));
            failures += 1;
            continue;
          }
        };

        let variables = evaluate(&assignments, false).unwrap();

        if variables != case.variables {
          eprintln!("unexpected variables for test case:\n{}", case.text);
          eprintln!("expected:");
          for (key, value) in &case.variables {
            eprintln!("  {key}='{value}'");
          }

          eprintln!("actual:");
          for (key, value) in variables {
            eprintln!("  {key}='{value}'");
          }

          failures += 1;
        }
      }

      for error in self.errors {
        let Err(parse_error) = Parser::parse(&error.text) else {
          eprintln!(
            "successfully parsed test case when it should have failed:\n\n{}",
            error.text,
          );
          failures += 1;
          continue;
        };

        let message = message(&parse_error);

        if message != error.message {
          eprintln!(
            "unexpected error message for test case:\n\n{}\nexpected:\n\n{}\nactual:\n\n{message}",
            error.text, error.message,
          );
          failures += 1;
        }
      }

      assert!(failures <= 0, "test failed");
    }
  }

  fn message(error: &ParseError) -> String {
    let column = error.text[..error.column].chars().count();

    format!("error: {}\n{}\n{:column$}^\n", error.kind, error.text, "")
  }

  #[test]
  fn assignments() {
    Test::new()
      .case("A=b", &[("A", "b")])
      .case("A=b\n", &[("A", "b")])
      .case("A=b\nC=d\n", &[("A", "b"), ("C", "d")])
      .case("A=b\nA=c\n", &[("A", "b"), ("A", "c")])
      .run();
  }

  #[test]
  fn keys() {
    Test::new()
      .case("Z=b", &[("Z", "b")])
      .case("a=b", &[("a", "b")])
      .case("z=b", &[("z", "b")])
      .case("__=b", &[("__", "b")])
      .case("_AZaz09.=b", &[("_AZaz09.", "b")])
      .run();
  }

  #[test]
  fn values() {
    Test::new()
      .case("A=", &[("A", "")])
      .case("A=\nB=c", &[("A", ""), ("B", "c")])
      .case("A=b=c", &[("A", "b=c")])
      .case("A=é", &[("A", "é")])
      .case("A=~/b", &[("A", "~/b")])
      .case("A=b;c", &[("A", "b;c")])
      .case("A=`b`", &[("A", "`b`")])
      .case("A=b*c&d|e<f>g(h)[i]!j?", &[("A", "b*c&d|e<f>g(h)[i]!j?")])
      .case("A=b\0c", &[("A", "b\0c")])
      .case("A=b\u{a0}c", &[("A", "b\u{a0}c")])
      .run();
  }

  #[test]
  fn whitespace() {
    Test::new()
      .case(" \tA \t= \tb", &[("A", "b")])
      .case("A=b \t\nC=d", &[("A", "b"), ("C", "d")])
      .case("A= \t\nB=c", &[("A", ""), ("B", "c")])
      .case("A=b ", &[("A", "b")])
      .case("A= ", &[("A", "")])
      .error(
        "A\u{a0}=b",
        "
          error: expected `=`
          A\u{a0}=b
           ^
        ",
      )
      .error(
        "\u{c}A=b",
        "
          error: expected variable name
          \u{c}A=b
          ^
        ",
      )
      .case("A=\u{a0}b", &[("A", "\u{a0}b")])
      .case("A=\u{c}b", &[("A", "\u{c}b")])
      .case("A=b\u{a0}\n", &[("A", "b\u{a0}")])
      .run();
  }

  #[test]
  fn unquoted_whitespace() {
    Test::new()
      .error(
        r"
          A=b c
        ",
        r"
          error: unquoted whitespace
          A=b c
             ^
        ",
      )
      .error(
        r"
          A=b  c
        ",
        r"
          error: unquoted whitespace
          A=b  c
             ^
        ",
      )
      .error(
        r#"
          A="b" c
        "#,
        r#"
          error: unquoted whitespace
          A="b" c
               ^
        "#,
      )
      .error(
        r"
          export A=b C=d
        ",
        r"
          error: unquoted whitespace
          export A=b C=d
                    ^
        ",
      )
      .error(
        "B=1\nA=$B c",
        r"
          error: unquoted whitespace
          A=$B c
              ^
        ",
      )
      .run();
  }

  #[test]
  fn blank_lines() {
    Test::new()
      .case("", &[])
      .case(" \t", &[])
      .case(" ", &[])
      .case("\n", &[])
      .case("\n \t\nA=b\n\nC=d\n\n", &[("A", "b"), ("C", "d")])
      .run();
  }

  #[test]
  fn comments() {
    Test::new()
      .case("#\n", &[])
      .case("# A=b\n", &[])
      .case(" \t# foo\nA=b\n# bar\nC=d\n", &[("A", "b"), ("C", "d")])
      .run();
  }

  #[test]
  fn comment_without_trailing_newline() {
    Test::new().case("# foo", &[]).run();
  }

  #[test]
  fn inline_comments() {
    Test::new()
      .case("A=b # c", &[("A", "b")])
      .case("A=b #c\nD=e", &[("A", "b"), ("D", "e")])
      .case("A=b\t# c", &[("A", "b")])
      .case("A=b #", &[("A", "b")])
      .case("A= # c", &[("A", "")])
      .case("A=#b", &[("A", "")])
      .case("A='b' # c", &[("A", "b")])
      .case("A=\"b\" # c", &[("A", "b")])
      .case("A=b # it's\nC=d", &[("A", "b"), ("C", "d")])
      .case("A=b # \"c\nD=e", &[("A", "b"), ("D", "e")])
      .case("A=# it's", &[("A", "")])
      .case("A=# it's\nB=c", &[("A", ""), ("B", "c")])
      .case("A=# \"\nC=d\n# \"", &[("A", ""), ("C", "d")])
      .run();
  }

  #[test]
  fn hash_without_preceding_whitespace_is_not_a_comment() {
    Test::new()
      .case("A=b#c", &[("A", "b#c")])
      .case("A='b'#c", &[("A", "b#c")])
      .case("A=\"b\"#c", &[("A", "b#c")])
      .run();
  }

  #[test]
  fn export() {
    Test::new()
      .case("export A=b", &[("A", "b")])
      .case(" \texport \tA=b", &[("A", "b")])
      .case("export=b", &[("export", "b")])
      .case("exportA=b", &[("exportA", "b")])
      .case("export export=b", &[("export", "b")])
      .run();
  }

  #[test]
  fn single_quotes() {
    Test::new()
      .case("A='\"$B`\\'", &[("A", "\"$B`\\")])
      .case("A=''", &[("A", "")])
      .case("A=' b # c '", &[("A", " b # c ")])
      .case("A='é'", &[("A", "é")])
      .case("A='b\n# c\n'\nD=e", &[("A", "b\n# c\n"), ("D", "e")])
      .case("A=b'c'd'e''f'", &[("A", "bcdef")])
      .run();
  }

  #[test]
  fn unterminated_single_quote() {
    Test::new()
      .error(
        r"
          A='b
        ",
        r"
          error: unterminated quote
          A='b
            ^
        ",
      )
      .error(
        r"
          A=it's
          B=c
        ",
        r"
          error: unterminated quote
          A=it's
              ^
        ",
      )
      .error(
        r"
          A=b
          C='d
          e
        ",
        r"
          error: unterminated quote
          C='d
            ^
        ",
      )
      .run();
  }

  #[test]
  fn double_quotes() {
    Test::new()
      .case(r#"A="""#, &[("A", "")])
      .case(r#"A=" b # c ""#, &[("A", " b # c ")])
      .case(r#"A="'b'""#, &[("A", "'b'")])
      .case(r#"A="é""#, &[("A", "é")])
      .case("A=\"b\n# c\n\"\nD=e", &[("A", "b\n# c\n"), ("D", "e")])
      .case("A=\"b \n\n c\"\nD=e", &[("A", "b \n\n c"), ("D", "e")])
      .case(r#"A=b"c"'d'"e""f"g"#, &[("A", "bcdefg")])
      .case(r#"A={"b":1}"#, &[("A", "{b:1}")])
      .run();
  }

  #[test]
  fn double_quote_escapes() {
    Test::new()
      .case(r#"A="\\""#, &[("A", r"\")])
      .case(r#"A="\"""#, &[("A", r#"""#)])
      .case(r#"A="\$""#, &[("A", "$")])
      .case(r#"A="\n""#, &[("A", "\n")])
      .case(r#"A="\'""#, &[("A", "'")])
      .case(r#"A="\ ""#, &[("A", " ")])
      .case(r#"A="b\\n\"c""#, &[("A", r#"b\n"c"#)])
      .run();
  }

  #[test]
  fn unquoted_escapes() {
    Test::new()
      .case(r"A=\\", &[("A", r"\")])
      .case(r#"A=\""#, &[("A", r#"""#)])
      .case(r"A=\$", &[("A", "$")])
      .case(r"A=\n", &[("A", "\n")])
      .case(r"A=\'", &[("A", "'")])
      .case(r"A=b\ c", &[("A", "b c")])
      .case(r"A=b\ ", &[("A", "b ")])
      .case(r"A='b'\''c'", &[("A", "b'c")])
      .run();
  }

  #[test]
  fn unterminated_double_quote() {
    Test::new()
      .error(
        r#"
          A="b\"
        "#,
        r#"
          error: unterminated quote
          A="b\"
            ^
        "#,
      )
      .error(
        r#"
          A=b
          C="d
          e
        "#,
        r#"
          error: unterminated quote
          C="d
            ^
        "#,
      )
      .run();
  }

  #[test]
  fn invalid_escape_sequence() {
    Test::new()
      .error(
        r#"
          A="b\t"
        "#,
        r#"
          error: invalid escape sequence
          A="b\t"
              ^
        "#,
      )
      .error(
        r#"A="b\"#,
        r#"
          error: invalid escape sequence
          A="b\
              ^
        "#,
      )
      .error(
        r#"
          A="b\
          c"
        "#,
        r#"
          error: invalid escape sequence
          A="b\
              ^
        "#,
      )
      .error(
        r#"
          A="\`"
        "#,
        r#"
          error: invalid escape sequence
          A="\`"
             ^
        "#,
      )
      .error(
        r"
          A=b\tc
        ",
        r"
          error: invalid escape sequence
          A=b\tc
             ^
        ",
      )
      .error(
        r"A=b\",
        r"
          error: invalid escape sequence
          A=b\
             ^
        ",
      )
      .run();
  }

  #[test]
  fn backslash_newline_in_unquoted_value() {
    Test::new()
      .error(
        "A=\\\t",
        "
          error: invalid escape sequence
          A=\\\t
            ^
        ",
      )
      .error(
        r"
          A=b\
          C=d
        ",
        r"
          error: invalid escape sequence
          A=b\
             ^
        ",
      )
      .run();
  }

  #[test]
  fn carriage_return_line_feed() {
    Test::new()
      .case("A=b\r\nC=d\r\n", &[("A", "b"), ("C", "d")])
      .case("\r\n# b\r\n \t\r\nA=b\r\n", &[("A", "b")])
      .case("A=\r\nB=c\r\n", &[("A", ""), ("B", "c")])
      .case("A=b # c\r\nD=e\r\n", &[("A", "b"), ("D", "e")])
      .case("A=b \r\nC=d\r\n", &[("A", "b"), ("C", "d")])
      .case("A='b\r\nc'\r\n", &[("A", "b\r\nc")])
      .case("A=\"b\r\nc\"\r\n", &[("A", "b\r\nc")])
      .run();
  }

  #[test]
  fn unpaired_carriage_return() {
    Test::new()
      .error(
        "A\r=b",
        r"
          error: expected `=`
          A
           ^
        ",
      )
      .error(
        "A=b\r",
        r"
          error: unpaired carriage return
          A=b
             ^
        ",
      )
      .error(
        "A=b\rC=d",
        r"
          error: unpaired carriage return
          A=b
             ^
        ",
      )
      .error(
        "A=\rb",
        r"
          error: unpaired carriage return
          A=
            ^
        ",
      )
      .error(
        "\rA=b",
        r"
          error: unpaired carriage return

          ^
        ",
      )
      .error(
        "# c\rA=b",
        r"
          error: unpaired carriage return
          # c
             ^
        ",
      )
      .run();
  }

  #[test]
  fn carriage_return_in_quotes() {
    Test::new()
      .case("A='b\rc'", &[("A", "b\rc")])
      .case("A=\"b\rc\"", &[("A", "b\rc")])
      .run();
  }

  #[test]
  fn byte_order_mark() {
    Test::new().case("\u{feff}A=b", &[("A", "b")]).run();
  }

  #[test]
  fn substitution() {
    Test::new()
      .case("B=1\nA=$B", &[("B", "1"), ("A", "1")])
      .case("B=1\nA=${B}", &[("B", "1"), ("A", "1")])
      .case("B=1\nA=b${B}c", &[("B", "1"), ("A", "b1c")])
      .case("B=1\nA=$B$B", &[("B", "1"), ("A", "11")])
      .case("B=1\nA=${B}${B}", &[("B", "1"), ("A", "11")])
      .case("B=1\nA=$B.c", &[("B", "1"), ("A", "1.c")])
      .case("B=1\nA=$B/c", &[("B", "1"), ("A", "1/c")])
      .case("B=1\nA=$B # c", &[("B", "1"), ("A", "1")])
      .case("B=1\nA=$B  # c", &[("B", "1"), ("A", "1")])
      .case("B_C=1\nA=${B_C}", &[("B_C", "1"), ("A", "1")])
      .case("B.C=1\nA=${B.C}", &[("B.C", "1"), ("A", "1")])
      .run();
  }

  #[test]
  fn substitution_in_double_quotes() {
    Test::new()
      .case("B=1\nA=\"${B}\"", &[("B", "1"), ("A", "1")])
      .case("B=1\nA=\"b${B}c\"", &[("B", "1"), ("A", "b1c")])
      .case("B=1\nA=\"b $B c\"", &[("B", "1"), ("A", "b 1 c")])
      .case("B=1\nA=\"\\$B\"", &[("B", "1"), ("A", "$B")])
      .run();
  }

  #[test]
  fn substitution_before_closing_double_quote() {
    Test::new()
      .case("B=1\nA=\"$B\"", &[("B", "1"), ("A", "1")])
      .case("B=1\nA=\"b$B\"", &[("B", "1"), ("A", "b1")])
      .case("B=1\nA=\"$B\" # c", &[("B", "1"), ("A", "1")])
      .run();
  }

  #[test]
  fn substitution_before_quote() {
    Test::new()
      .case("B=1\nA=$B'c'", &[("B", "1"), ("A", "1c")])
      .case("B=1\nA=$B\"c\"", &[("B", "1"), ("A", "1c")])
      .run();
  }

  #[test]
  fn substitution_before_escape() {
    Test::new()
      .case("B=1\nA=$B\\n", &[("B", "1"), ("A", "1\n")])
      .case("B=1\nA=\"$B\\n\"", &[("B", "1"), ("A", "1\n")])
      .case("B=1\nA=$B\\ c", &[("B", "1"), ("A", "1 c")])
      .case("B=1\nA=$B\\'", &[("B", "1"), ("A", "1'")])
      .error(
        "B=1\nA=$B\\t",
        r"
          error: invalid escape sequence
          A=$B\t
              ^
        ",
      )
      .run();
  }

  #[test]
  fn no_substitution_in_single_quotes() {
    Test::new()
      .case("B=1\nA='$B ${B}'", &[("B", "1"), ("A", "$B ${B}")])
      .run();
  }

  #[test]
  fn escaped_dollar_is_not_substituted() {
    Test::new()
      .case("B=1\nA=\\$B", &[("B", "1"), ("A", "$B")])
      .case("B=1\nA=\\${B}", &[("B", "1"), ("A", "${B}")])
      .run();
  }

  #[test]
  fn substituted_values_are_not_reparsed() {
    Test::new()
      .case("B='b c'\nA=$B", &[("B", "b c"), ("A", "b c")])
      .case("B='$C'\nC=1\nA=$B", &[("B", "$C"), ("C", "1"), ("A", "$C")])
      .run();
  }

  #[test]
  fn undefined_variables_are_empty() {
    Test::new()
      .case("A=b${DOTENVUNDEFINED}c", &[("A", "bc")])
      .case("A=b$DOTENVUNDEFINED", &[("A", "b")])
      .case("A=$B\nB=1", &[("A", ""), ("B", "1")])
      .run();
  }

  #[test]
  fn substitution_uses_most_recent_assignment() {
    Test::new()
      .case("A=1\nA=${A}2", &[("A", "1"), ("A", "12")])
      .case(
        "A=1\nB=$A\nA=2\nC=$A",
        &[("A", "1"), ("B", "1"), ("A", "2"), ("C", "2")],
      )
      .run();
  }

  #[test]
  fn substitution_from_environment() {
    Test::new()
      .case("A=${CARGO_PKG_NAME}", &[("A", "just")])
      .case("CARGO_PKG_NAME=b\nA=${CARGO_PKG_NAME}", &[("A", "just")])
      .run();
  }

  #[test]
  fn variable_with_underscore() {
    Test::new()
      .case("B_C=1\nA=$B_C", &[("B_C", "1"), ("A", "1")])
      .run();
  }

  #[test]
  fn variable_names_are_ascii() {
    Test::new()
      .case("B=1\nA=$Bé", &[("B", "1"), ("A", "1é")])
      .run();
  }

  #[test]
  fn dollar_without_variable() {
    Test::new()
      .error(
        "A=$",
        r"
          error: invalid variable substitution
          A=$
             ^
        ",
      )
      .error(
        "A=b$ c",
        r"
          error: invalid variable substitution
          A=b$ c
              ^
        ",
      )
      .error(
        "A=\"b$ c\"",
        r#"
          error: invalid variable substitution
          A="b$ c"
               ^
        "#,
      )
      .error(
        "A=$é",
        r"
          error: invalid variable substitution
          A=$é
             ^
        ",
      )
      .error(
        "A=b$",
        r"
          error: invalid variable substitution
          A=b$
              ^
        ",
      )
      .error(
        r#"
          A="b$"
        "#,
        r#"
          error: invalid variable substitution
          A="b$"
               ^
        "#,
      )
      .error(
        r"
          A=$/b
        ",
        r"
          error: invalid variable substitution
          A=$/b
             ^
        ",
      )
      .error(
        r"
          A=$'b'
        ",
        r"
          error: invalid variable substitution
          A=$'b'
             ^
        ",
      )
      .run();
  }

  #[test]
  fn default_values() {
    Test::new()
      .case("A=${B:-c}", &[("A", "c")])
      .case("B=1\nA=${B:-c}", &[("B", "1"), ("A", "1")])
      .case("B=\nA=${B:-c}", &[("B", ""), ("A", "c")])
      .case("A=${CARGO_PKG_NAME:-c}", &[("A", "just")])
      .case("A=${B:-}", &[("A", "")])
      .case("A=${B:-c}d", &[("A", "cd")])
      .case("A=${B:-c d}", &[("A", "c d")])
      .case("A=${B:-c #d}", &[("A", "c #d")])
      .case("A=\"${B:-c d}\"", &[("A", "c d")])
      .case("C=1\nA=${B:-x$C}", &[("C", "1"), ("A", "x1")])
      .case("A=${B:-${C:-${D:-e}}}", &[("A", "e")])
      .case("A=${B:-\\}\\$}", &[("A", "}$")])
      .error(
        r#"
          A=${B:-"c"}
        "#,
        r#"
          error: invalid variable substitution
          A=${B:-"c"}
                 ^
        "#,
      )
      .error(
        r"
          A=${B:-'c'}
        ",
        r"
          error: invalid variable substitution
          A=${B:-'c'}
                 ^
        ",
      )
      .error(
        "A=${B:-c",
        r"
          error: invalid variable substitution
          A=${B:-c
                  ^
        ",
      )
      .error(
        r"
          A=${B:-c
          d}
        ",
        r"
          error: invalid variable substitution
          A=${B:-c
                  ^
        ",
      )
      .run();
  }

  #[test]
  fn default_depth() {
    fn text(depth: usize) -> String {
      format!("A={}{}", "${B:-".repeat(depth), "}".repeat(depth))
    }

    assert!(Parser::parse(&text(RECURSION_LIMIT)).is_ok());

    assert_eq!(
      Parser::parse(&text(RECURSION_LIMIT + 1)).unwrap_err().kind,
      ParseErrorKind::SubstitutionDepthExceeded,
    );
  }

  #[test]
  fn readme() {
    let readme = fs::read_to_string("README.md").unwrap();

    let mut blocks = Vec::new();
    let mut lines = readme.lines();

    while let Some(line) = lines.next() {
      if line == "```dotenv" {
        blocks.push(
          lines
            .by_ref()
            .take_while(|line| *line != "```")
            .collect::<Vec<&str>>()
            .join("\n"),
        );
      }
    }

    let [first, second] = blocks.as_slice() else {
      panic!(
        "expected two dotenv blocks in README.md, found {}",
        blocks.len(),
      );
    };

    Test::new()
      .case(
        first,
        &[
          ("DATABASE_ADDRESS", "localhost:6379"),
          ("SERVER_PORT", "1337"),
        ],
      )
      .case(
        second,
        &[
          ("FOO", "value"),
          ("EMPTY", ""),
          ("EXPORT", "value"),
          ("INLINE", "value"),
          ("SUB", "value"),
          ("BRACE", "value_suffix"),
          ("SINGLE", "two words # $FOOBAR \\n"),
          ("DOUBLE", "value and $"),
          ("ESCAPE", "'\"$ \\"),
          ("MULTILINE", "hello\nmy friend"),
          ("DEFAULT", "default"),
        ],
      )
      .run();
  }

  #[test]
  fn invalid_substitution() {
    Test::new()
      .error(
        "A=${B-c}",
        r"
          error: invalid variable substitution
          A=${B-c}
               ^
        ",
      )
      .error(
        "A=${B:?c}",
        r"
          error: invalid variable substitution
          A=${B:?c}
               ^
        ",
      )
      .error(
        "A=${B:+c}",
        r"
          error: invalid variable substitution
          A=${B:+c}
               ^
        ",
      )
      .error(
        "A=${}",
        r"
          error: empty variable substitution
          A=${}
              ^
        ",
      )
      .error(
        "A=${ B }",
        r"
          error: invalid variable substitution
          A=${ B }
              ^
        ",
      )
      .error(
        "A=${B(C)}",
        r"
          error: invalid variable substitution
          A=${B(C)}
               ^
        ",
      )
      .error(
        "A=$5",
        r"
          error: invalid variable substitution
          A=$5
             ^
        ",
      )
      .error(
        "A=b$5c",
        r"
          error: invalid variable substitution
          A=b$5c
              ^
        ",
      )
      .error(
        "A=b$$c",
        r"
          error: invalid variable substitution
          A=b$$c
              ^
        ",
      )
      .error(
        r#"
          A="b${B"
        "#,
        r#"
          error: invalid variable substitution
          A="b${B"
                 ^
        "#,
      )
      .error(
        r"
          A=b$5
        ",
        r"
          error: invalid variable substitution
          A=b$5
              ^
        ",
      )
      .run();
  }

  #[test]
  fn command_substitution() {
    Test::new()
      .error(
        "A=$(b)",
        r"
          error: invalid variable substitution
          A=$(b)
             ^
        ",
      )
      .error(
        "A=\"$(b)\"",
        r#"
          error: invalid variable substitution
          A="$(b)"
              ^
        "#,
      )
      .error(
        r"
          A=$(b c)
        ",
        r"
          error: invalid variable substitution
          A=$(b c)
             ^
        ",
      )
      .run();
  }

  #[test]
  fn expected_key() {
    Test::new()
      .error(
        r"
          =b
        ",
        r"
          error: expected variable name
          =b
          ^
        ",
      )
      .error(
        r"
          1A=b
        ",
        r"
          error: expected variable name
          1A=b
          ^
        ",
      )
      .error(
        r"
          é=b
        ",
        r"
          error: expected variable name
          é=b
          ^
        ",
      )
      .error(
        r"
          A=b
          =c
        ",
        r"
          error: expected variable name
          =c
          ^
        ",
      )
      .error(
        r"
          export =b
        ",
        r"
          error: expected variable name
          export =b
                 ^
        ",
      )
      .error(
        r"
          export 1A=b
        ",
        r"
          error: expected variable name
          export 1A=b
                 ^
        ",
      )
      .error(
        "export ",
        "error: expected variable name\nexport \n       ^\n",
      )
      .run();
  }

  #[test]
  fn expected_equals() {
    Test::new()
      .error(
        r"
          A
        ",
        r"
          error: expected `=`
          A
           ^
        ",
      )
      .error(
        "A",
        r"
          error: expected `=`
          A
           ^
        ",
      )
      .error("A ", "error: expected `=`\nA \n  ^\n")
      .error(
        r"
          A B=c
        ",
        r"
          error: expected `=`
          A B=c
            ^
        ",
      )
      .error(
        r"
          A-B=c
        ",
        r"
          error: expected `=`
          A-B=c
           ^
        ",
      )
      .error(
        r"
          A: b
        ",
        r"
          error: expected `=`
          A: b
           ^
        ",
      )
      .error(
        "export",
        r"
          error: expected `=`
          export
                ^
        ",
      )
      .error(
        "export A",
        r"
          error: expected `=`
          export A
                  ^
        ",
      )
      .error(
        r"
          export A
        ",
        r"
          error: expected `=`
          export A
                  ^
        ",
      )
      .run();
  }

  #[test]
  fn error_location() {
    assert_eq!(
      Parser::parse("A=b\nC=d e\n").unwrap_err(),
      ParseError {
        column: 3,
        kind: ParseErrorKind::UnquotedWhitespace,
        line: 1,
        text: "C=d e".into(),
      },
    );
  }
}
