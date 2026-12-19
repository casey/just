use super::*;

type ParseResult<T = ()> = Result<T, ParseError>;

pub(crate) struct Parser<'a> {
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
    Self { index: 0, text }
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
    let index = self.index;

    self.presume_str("${")?;

    let start = self.index;

    if self.accept_key_start() {
      self.accept_while(|next| matches!(next, 'A'..='Z' | 'a'..='z' | '0'..='9' | '_' | '.'));
    }

    let name = &self.text[start..self.index];

    if name.is_empty() || !self.accept('}') {
      return Err(ParseError::new(
        self.text,
        index,
        ParseErrorKind::InvalidSubstitution,
      ));
    }

    value.push_variable(name);

    Ok(())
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
    let index = self.index;

    self.presume('$')?;

    let start = self.index;

    if self.accept_key_start() {
      self.accept_while(|next| matches!(next, 'A'..='Z' | 'a'..='z' | '0'..='9' | '_'));
    }

    let name = &self.text[start..self.index];

    if name.is_empty() {
      return Err(ParseError::new(
        self.text,
        index,
        ParseErrorKind::InvalidSubstitution,
      ));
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

  enum Change {
    Accept,
    None,
  }

  struct Case {
    change: Change,
    dotenvy: Option<BTreeMap<String, String>>,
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
        change: Change::None,
        dotenvy: None,
      });
      self
    }

    fn accept(mut self, text: &str, variables: &[(&str, &str)]) -> Self {
      self.cases.push(Case {
        text: text.into(),
        variables: variables
          .iter()
          .copied()
          .map(|(key, value)| (key.into(), value.into()))
          .collect(),
        change: Change::Accept,
        dotenvy: None,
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

    fn change(mut self, text: &str, variables: &[(&str, &str)], dotenvy: &[(&str, &str)]) -> Self {
      assert_ne!(
        variables, dotenvy,
        "change test case expects the same variables from dotenvy:\n{text}",
      );

      self.cases.push(Case {
        text: text.into(),
        variables: variables
          .iter()
          .copied()
          .map(|(key, value)| (key.into(), value.into()))
          .collect(),
        dotenvy: Some(
          dotenvy
            .iter()
            .copied()
            .map(|(key, value)| (key.into(), value.into()))
            .collect(),
        ),
        change: Change::None,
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

        match case.change {
          Change::Accept => {
            let result = dotenvy::from_read_iter(io::Cursor::new(&case.text))
              .collect::<Result<BTreeMap<String, String>, dotenvy::Error>>();

            if result.is_ok() {
              eprintln!(
                "dotenvy successfully parsed test case when it should have failed:\n\n{}",
                case.text,
              );
              failures += 1;
            }
          }
          Change::None => {
            let mut variables = BTreeMap::new();

            for result in dotenvy::from_read_iter(io::Cursor::new(&case.text)) {
              let (key, value) = match result {
                Ok(variable) => variable,
                Err(err) => {
                  eprintln!(
                    "dotenvy failed to parse test case:\n\n{}\n\n{err}",
                    case.text,
                  );
                  failures += 1;
                  continue;
                }
              };

              variables.insert(key, value);
            }

            let expected = case.dotenvy.unwrap_or(case.variables);

            if variables != expected {
              eprintln!("expected dotenvy variables:");
              for (key, value) in &expected {
                eprintln!("  {key}={value}");
              }

              eprintln!("actual dotenvy variables:");
              for (key, value) in variables {
                eprintln!("  {key}={value}");
              }

              failures += 1;
            }
          }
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
      .accept("A=b ", &[("A", "b")])
      .accept("A= ", &[("A", "")])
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
      .change("A=\u{a0}b", &[("A", "\u{a0}b")], &[("A", "b")])
      .change("A=\u{c}b", &[("A", "\u{c}b")], &[("A", "b")])
      .change("A=b\u{a0}\n", &[("A", "b\u{a0}")], &[("A", "b")])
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
      .accept(" ", &[])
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
      .accept("A=# it's", &[("A", "")])
      .accept("A=# it's\nB=c", &[("A", ""), ("B", "c")])
      .change("A=# \"\nC=d\n# \"", &[("A", ""), ("C", "d")], &[("A", "")])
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
      .accept("A='\"$B`\\'", &[("A", "\"$B`\\")])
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
      .change(r"A=b\ ", &[("A", "b ")], &[("A", "b")])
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
    Test::new().accept("\u{feff}A=b", &[("A", "b")]).run();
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
      .change(
        "B=1\nA=$B  # c",
        &[("B", "1"), ("A", "1")],
        &[("B", "1"), ("A", "1 ")],
      )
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
      .accept("B=1\nA=\"$B\"", &[("B", "1"), ("A", "1")])
      .accept("B=1\nA=\"b$B\"", &[("B", "1"), ("A", "b1")])
      .accept("B=1\nA=\"$B\" # c", &[("B", "1"), ("A", "1")])
      .run();
  }

  #[test]
  fn substitution_before_quote() {
    Test::new()
      .accept("B=1\nA=$B'c'", &[("B", "1"), ("A", "1c")])
      .accept("B=1\nA=$B\"c\"", &[("B", "1"), ("A", "1c")])
      .run();
  }

  #[test]
  fn substitution_before_escape() {
    Test::new()
      .change(
        "B=1\nA=$B\\n",
        &[("B", "1"), ("A", "1\n")],
        &[("B", "1"), ("A", "1\\n")],
      )
      .change(
        "B=1\nA=\"$B\\n\"",
        &[("B", "1"), ("A", "1\n")],
        &[("B", "1"), ("A", "1\\n")],
      )
      .accept("B=1\nA=$B\\ c", &[("B", "1"), ("A", "1 c")])
      .accept("B=1\nA=$B\\'", &[("B", "1"), ("A", "1'")])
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
      .change(
        "CARGO_PKG_NAME=b\nA=${CARGO_PKG_NAME}",
        &[("A", "just")],
        &[("CARGO_PKG_NAME", "b"), ("A", "just")],
      )
      .run();
  }

  #[test]
  fn variable_with_underscore() {
    Test::new()
      .change(
        "B_C=1\nA=$B_C",
        &[("B_C", "1"), ("A", "1")],
        &[("B_C", "1"), ("A", "_C")],
      )
      .run();
  }

  #[test]
  fn variable_names_are_ascii() {
    Test::new()
      .change(
        "B=1\nA=$Bé",
        &[("B", "1"), ("A", "1é")],
        &[("B", "1"), ("A", "")],
      )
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
          error: invalid variable substitution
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
        r"
          A=${B:-c}
        ",
        r"
          error: invalid variable substitution
          A=${B:-c}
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
