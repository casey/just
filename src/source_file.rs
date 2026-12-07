use super::*;

#[derive(Debug, PartialEq, Eq, Ord, PartialOrd)]
pub(crate) struct SourceFile {
  pub(crate) path: Utf8PathBuf,
  pub(crate) src: String,
}

impl SourceFile {
  pub(crate) fn load(root: &Utf8Path, path: &Utf8Path) -> RunResult<Arc<Self>> {
    let src = fs::read_to_string(path).map_err(|io_error| Error::Load {
      path: path.into(),
      io_error,
    })?;

    let relative = path.strip_prefix(root.parent().unwrap()).unwrap_or(path);

    Ok(Arc::new(Self {
      path: relative.into(),
      src,
    }))
  }

  #[cfg(test)]
  pub(crate) fn test(src: &str) -> Arc<Self> {
    Arc::new(Self {
      path: "justfile".into(),
      src: src.into(),
    })
  }
}
