use super::*;

pub(crate) fn create_dir_all(path: &Utf8Path) -> RunResult {
  fs::create_dir_all(path).map_err(|source| Error::FilesystemIo {
    path: path.into(),
    source,
  })
}

pub(crate) fn is_file(path: &Utf8Path) -> RunResult<bool> {
  Ok(metadata_opt(path)?.is_some_and(|metadata| metadata.is_file()))
}

pub(crate) fn metadata_opt(path: &Utf8Path) -> RunResult<Option<fs::Metadata>> {
  match path.metadata() {
    Ok(metadata) => Ok(Some(metadata)),
    Err(source) => {
      if source.kind() == io::ErrorKind::NotFound {
        Ok(None)
      } else {
        Err(Error::FilesystemIo {
          path: path.into(),
          source,
        })
      }
    }
  }
}

pub(crate) fn open(path: &Utf8Path) -> RunResult<File> {
  File::open(path).map_err(|source| Error::FilesystemIo {
    path: path.into(),
    source,
  })
}

pub(crate) fn read_dir_opt(path: &Utf8Path) -> RunResult<Option<fs::ReadDir>> {
  match fs::read_dir(path) {
    Ok(read_dir) => Ok(Some(read_dir)),
    Err(source) => {
      if source.kind() == io::ErrorKind::NotFound {
        Ok(None)
      } else {
        Err(Error::FilesystemIo {
          path: path.into(),
          source,
        })
      }
    }
  }
}

pub(crate) fn read_to_string(path: &Utf8Path) -> RunResult<String> {
  fs::read_to_string(path).map_err(|source| Error::FilesystemIo {
    path: path.into(),
    source,
  })
}

pub(crate) fn read_to_string_opt(path: &Utf8Path) -> RunResult<Option<String>> {
  match fs::read_to_string(path) {
    Ok(text) => Ok(Some(text)),
    Err(source) => {
      if source.kind() == io::ErrorKind::NotFound {
        Ok(None)
      } else {
        Err(Error::FilesystemIo {
          path: path.into(),
          source,
        })
      }
    }
  }
}

pub(crate) fn remove_file(path: &Utf8Path) -> RunResult {
  fs::remove_file(path).map_err(|source| Error::FilesystemIo {
    path: path.into(),
    source,
  })
}
