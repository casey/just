use super::*;

/// The top-level type produced by the parser. Not all successful parses result
/// in valid justfiles, so additional consistency checks and name resolution
/// are performed by the `Analyzer`, which produces a `Justfile` from an `Ast`.
#[derive(Debug, Clone)]
pub(crate) struct Ast {
  pub(crate) dropped_comment: Option<Token>,
  pub(crate) items: Vec<Item>,
  pub(crate) list_features: Vec<(ListFeature, Token)>,
  pub(crate) origin: Origin,
  pub(crate) unstable_features: BTreeSet<UnstableFeature>,
  pub(crate) warnings: Vec<Warning>,
}

impl Ast {
  pub(crate) fn new(dropped_comment: Option<Token>, origin: Origin) -> Self {
    Self {
      dropped_comment,
      items: Vec::new(),
      list_features: Vec::new(),
      origin,
      unstable_features: BTreeSet::new(),
      warnings: Vec::new(),
    }
  }

  pub(crate) fn indentation(&self) -> Option<Indentation> {
    self.items.iter().find_map(|item| {
      if let Item::Setting(set) = item
        && let Setting::Indentation(_, indentation) = set.value
        && item.is_enabled()
      {
        Some(indentation)
      } else {
        None
      }
    })
  }

  pub(crate) fn fmt_items(&self, f: &mut Formatter, color: Color) -> fmt::Result {
    let mut newlines = 0;
    for (i, item) in self.items.iter().enumerate() {
      if matches!(item, Item::Newline) {
        newlines += 1;
        continue;
      }

      match newlines {
        0 => {}
        1 => writeln!(f)?,
        _ => {
          writeln!(f)?;
          writeln!(f)?;
        }
      }
      newlines = 0;

      if let Some(i) = i.checked_sub(1)
        && let Some(last) = self.items.get(i)
        && !matches!(last, Item::Newline)
      {
        write!(f, " ")?;
      } else {
        write!(f, "{}", color.margin())?;
      }

      write!(f, "{}", item.color_display(color))?;
    }

    Ok(())
  }
}

impl ColorDisplay for Ast {
  fn fmt(&self, f: &mut Formatter, color: Color) -> fmt::Result {
    self.fmt_items(f, color)?;

    if !self.items.is_empty() {
      writeln!(f)?;
    }

    Ok(())
  }
}
