use super::*;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Component(pub(crate) Vec<Fragment>);

impl Component {
  pub(crate) fn is_match(&self, name: &str) -> bool {
    if name.starts_with('.') && matches!(self.0.first(), Some(Fragment::Star)) {
      return false;
    }

    let mut rest = name;
    let mut star = false;

    for (i, fragment) in self.0.iter().enumerate() {
      match fragment {
        Fragment::Literal(literal) => {
          let last = i == self.0.len() - 1;
          if star && last {
            return rest.ends_with(literal);
          } else if star {
            let Some(index) = rest.find(literal) else {
              return false;
            };
            rest = &rest[index + literal.len()..];
          } else {
            let Some(suffix) = rest.strip_prefix(literal) else {
              return false;
            };
            rest = suffix;
          }

          star = false;
        }
        Fragment::Star => star = true,
      }
    }

    rest.is_empty() || star
  }

  pub(crate) fn literal(&self) -> Option<&str> {
    match self.0.as_slice() {
      [] => Some(""),
      [Fragment::Literal(literal)] => Some(literal),
      _ => None,
    }
  }

  pub(crate) fn push(&mut self, c: char) {
    if let Some(Fragment::Literal(literal)) = self.0.last_mut() {
      literal.push(c);
    } else {
      self.0.push(Fragment::Literal(c.into()));
    }
  }

  pub(crate) fn push_star(&mut self) {
    self.0.push(Fragment::Star);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn is_match() {
    #[track_caller]
    fn case(pattern: &str, name: &str, expected: bool) {
      let mut component = Component::default();

      for c in pattern.chars() {
        if c == '*' {
          component.push_star();
        } else {
          component.push(c);
        }
      }

      assert_eq!(component.is_match(name), expected);
    }

    case("", "", true);
    case("", "foo", false);
    case("foo", "foo", true);
    case("foo", "foobar", false);
    case("*", "", true);
    case("*", "foo", true);
    case("*", ".foo", false);
    case("*.just", "foo.just", true);
    case("*.just", ".just", false);
    case("*.just", "foo.justfile", false);
    case(".*.just", ".foo.just", true);
    case("foo*", "foo", true);
    case("foo*", "foobar", true);
    case("foo*", "barfoo", false);
    case("foo*bar", "foobar", true);
    case("foo*bar", "foo.bar", true);
    case("foo*bar", "foobarbaz", false);
    case("a*a", "a", false);
    case("a*a", "aa", true);
    case("a*b*c", "abc", true);
    case("a*b*c", "a.b.b.c", true);
    case("a*b*c", "a.c", false);
    case("a*b*", "a.b.c", true);
    case("*b*", "abc", true);
    case("*b*", "ac", false);
  }
}
