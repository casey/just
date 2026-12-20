use super::*;

type ParseResult<T = ()> = Result<T, ParseError>;

pub(crate) struct Parser<'a> {
  index: usize,
  text: &'a str,
}

impl<'a> Parser<'a> {
  fn advance(&mut self) {
    if let Some(next) = self.next() {
      self.index += next.len_utf8();
    }
  }

  fn done(&self) -> bool {
    self.index == self.text.len()
  }

  fn new(text: &'a str) -> Self {
    Self { index: 0, text }
  }

  fn next(&self) -> Option<char> {
    self.text[self.index..].chars().next()
  }

  fn next_is(&self, c: char) -> bool {
    self.next().is_some_and(|next| next == c)
  }

  pub(crate) fn parse(text: &'a str) -> ParseResult<Glob> {
    Self::new(text).parse_glob()
  }

  fn parse_component(&mut self) -> ParseResult<Component> {
    let mut component = Component::default();

    while let Some(next) = self.next() {
      match next {
        '/' => break,
        '*' => self.parse_star(&mut component)?,
        '\\' => return Err(ParseError::Backslash),
        '?' | '[' | ']' | '{' | '}' => return Err(ParseError::Reserved { character: next }),
        _ => {
          component.push(next);
          self.advance();
        }
      }
    }

    Ok(component)
  }

  fn parse_glob(mut self) -> ParseResult<Glob> {
    let mut components = vec![self.parse_component()?];

    while !self.done() {
      self.presume('/')?;
      components.push(self.parse_component()?);
    }

    let mut prefix = String::new();

    let mut literal = None;

    for (i, component) in components.iter().enumerate() {
      let Some(literal) = component.literal() else {
        literal = Some(i);
        break;
      };

      prefix.push_str(literal);

      if i + 1 < components.len() {
        prefix.push('/');
      }
    }

    components.drain(..literal.unwrap_or(components.len()));

    for component in &components {
      if let Some(literal) = component.literal() {
        match literal {
          "" => return Err(ParseError::EmptyComponent),
          "." => return Err(ParseError::CurrentDirectory),
          ".." => return Err(ParseError::ParentDirectory),
          _ => {}
        }
      }
    }

    Ok(Glob { components, prefix })
  }

  fn parse_star(&mut self, component: &mut Component) -> ParseResult {
    self.presume('*')?;

    if self.next_is('*') {
      return Err(ParseError::Recursive);
    }

    component.push_star();

    Ok(())
  }

  fn presume(&mut self, c: char) -> ParseResult {
    if self.next_is(c) {
      self.advance();
      Ok(())
    } else {
      Err(ParseError::internal(format!("expected `{c}`")))
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    Fragment::{Literal, Star},
  };

  #[track_caller]
  fn case(text: &str, prefix: &str, components: &[&[Fragment]]) {
    assert_eq!(
      Parser::parse(text).unwrap(),
      Glob {
        components: components
          .iter()
          .map(|fragments| Component(fragments.to_vec()))
          .collect(),
        prefix: prefix.into(),
      },
    );
  }

  #[track_caller]
  fn error(text: &str, expected: ParseError) {
    assert_eq!(Parser::parse(text).unwrap_err(), expected);
  }

  #[test]
  fn literal_paths_are_prefix() {
    case("", "", &[]);
    case("foo", "foo", &[]);
    case("foo/bar", "foo/bar", &[]);
    case("/foo//bar/", "/foo//bar/", &[]);
  }

  #[test]
  fn stars() {
    case("*", "", &[&[Star]]);
    case("*.just", "", &[&[Star, Literal(".just".into())]]);
    case(
      "foo*bar*baz",
      "",
      &[&[
        Literal("foo".into()),
        Star,
        Literal("bar".into()),
        Star,
        Literal("baz".into()),
      ]],
    );
  }

  #[test]
  fn prefix_ends_at_first_star_component() {
    case(
      "~/foo/*.just",
      "~/foo/",
      &[&[Star, Literal(".just".into())]],
    );
    case("../foo/./*", "../foo/./", &[&[Star]]);
    case(
      "foo/*/bar/*",
      "foo/",
      &[&[Star], &[Literal("bar".into())], &[Star]],
    );
  }

  #[test]
  fn reserved_characters() {
    for character in ['?', '[', ']', '{', '}'] {
      error(
        &format!("foo{character}"),
        ParseError::Reserved { character },
      );
    }
  }

  #[test]
  fn backslash() {
    error("foo\\*.just", ParseError::Backslash);
  }

  #[test]
  fn recursive() {
    error("**", ParseError::Recursive);
    error("foo/**/bar", ParseError::Recursive);
  }

  #[test]
  fn empty_component() {
    error("*/", ParseError::EmptyComponent);
    error("*//foo", ParseError::EmptyComponent);
  }

  #[test]
  fn current_directory() {
    error("*/./foo", ParseError::CurrentDirectory);
  }

  #[test]
  fn parent_directory() {
    error("*/..", ParseError::ParentDirectory);
  }
}
