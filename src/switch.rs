use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Switch {
  Long(String),
  Short(char),
}

impl Switch {
  pub(crate) fn apply(
    self,
    recipe: &Recipe,
    long: &BTreeMap<&str, usize>,
    short: &BTreeMap<char, usize>,
    arguments: &mut [Value],
    rest: &[&str],
    i: &mut usize,
    value: Option<&str>,
    last: bool,
  ) -> RunResult {
    let index = match &self {
      Self::Long(name) => long.get(name.as_str()),
      Self::Short(name) => short.get(name),
    };

    let Some(&index) = index else {
      if self.is_help() {
        if value.is_some() {
          return Err(Error::FlagWithValue {
            recipe: recipe.name().into(),
            switch: self,
          });
        }
        return Err(Error::Help {
          recipe: Box::new(recipe.clone()),
        });
      }

      return Err(Error::UnknownOption {
        recipe: recipe.name().into(),
        switch: self,
      });
    };

    let parameter = &recipe.parameters[index];

    let value = if parameter.flag || parameter.value.is_some() {
      if value.is_some() {
        return Err(Error::FlagWithValue {
          recipe: recipe.name().into(),
          switch: self,
        });
      }
      "true"
    } else if !last {
      return Err(Error::NonFinalOptionWithValue {
        recipe: recipe.name().into(),
        switch: self,
      });
    } else if let Some(value) = value {
      value
    } else {
      let Some(&value) = rest.get(*i + 1) else {
        return Err(Error::OptionMissingValue {
          recipe: recipe.name().into(),
          switch: self,
        });
      };
      *i += 1;
      value
    };

    let group = &mut arguments[index];

    if !group.is_empty() && !parameter.kind.is_variadic() && !parameter.multiple {
      return Err(Error::DuplicateOption {
        recipe: recipe.name().into(),
        switch: self,
      });
    }

    group.push(value);

    Ok(())
  }

  fn is_help(&self) -> bool {
    match self {
      Self::Long(name) => name == "help",
      Self::Short(name) => *name == 'h',
    }
  }
}

impl Display for Switch {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match &self {
      Self::Long(long) => write!(f, "--{long}"),
      Self::Short(short) => write!(f, "-{short}"),
    }
  }
}
