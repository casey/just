use super::*;

#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub(crate) struct Source {
  pub(crate) path: Utf8PathBuf,
  pub(crate) text: String,
}

impl Source {
  pub(crate) fn load(root: &Utf8Path, path: &Utf8Path) -> RunResult<Arc<Self>> {
    let text = fs::read_to_string(path).map_err(|io_error| Error::Load {
      path: path.into(),
      io_error,
    })?;

    let relative = path.strip_prefix(root.parent().unwrap()).unwrap_or(path);

    Ok(Arc::new(Self {
      path: relative.into(),
      text,
    }))
  }

  #[cfg(test)]
  pub(crate) fn test(text: &str) -> Arc<Self> {
    Arc::new(Self {
      path: "justfile".into(),
      text: text.into(),
    })
  }
}
