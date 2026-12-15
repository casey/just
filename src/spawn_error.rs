use super::*;

#[derive(Debug)]
pub(crate) enum SpawnError {
  Io(io::Error),
  WorkingDirectory {
    path: Utf8PathBuf,
    source: io::Error,
  },
}

impl SpawnError {
  pub(crate) fn new(command: &Command, io_error: io::Error) -> Self {
    if let Some(path) = command.get_current_dir()
      && let Err(source) = path.join(".").metadata()
    {
      return Self::WorkingDirectory {
        path: path.to_owned().into_utf8().unwrap(),
        source,
      };
    }

    Self::Io(io_error)
  }
}

impl Display for SpawnError {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Io(io_error) => write!(f, "{io_error}"),
      Self::WorkingDirectory { path, source } => {
        write!(f, "could not access working directory `{path}`: {source}")
      }
    }
  }
}
