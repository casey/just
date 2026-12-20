use {super::*, component::Component, fragment::Fragment, parser::Parser};

pub(crate) use parse_error::ParseError;

mod component;
mod fragment;
mod parse_error;
mod parser;

#[derive(Debug, PartialEq)]
pub(crate) struct Glob {
  pub(crate) components: Vec<Component>,
  pub(crate) prefix: String,
}

impl Glob {
  pub(crate) fn glob(&self, base: &Utf8Path, pattern: &Token) -> RunResult<Vec<Utf8PathBuf>> {
    fn missing(error: &io::Error) -> bool {
      matches!(
        error.kind(),
        io::ErrorKind::NotADirectory | io::ErrorKind::NotFound
      )
    }

    let mut candidates = vec![base.to_owned()];

    for component in &self.components {
      let mut next = Vec::new();

      for directory in candidates {
        if let Some(literal) = component.literal() {
          next.push(directory.join(literal));
          continue;
        }

        let entries = match fs::read_dir(&directory) {
          Ok(entries) => entries,
          Err(source) => {
            if missing(&source) {
              continue;
            }

            return Err(Error::FilesystemIo {
              path: directory,
              source,
            });
          }
        };

        for entry in entries {
          let entry = entry.map_err(|source| Error::FilesystemIo {
            path: directory.clone(),
            source,
          })?;

          if let Some(name) = entry.file_name().to_str()
            && component.is_match(name)
          {
            next.push(directory.join(name));
          }
        }
      }

      candidates = next;
    }

    candidates.sort();

    let mut matches = Vec::new();

    for candidate in candidates {
      match candidate.metadata() {
        Ok(metadata) => {
          if metadata.is_file() {
            matches.push(candidate);
          } else {
            return Err(Error::GlobImportNotFile {
              path: candidate,
              pattern: pattern.clone(),
            });
          }
        }
        Err(source) => {
          if !missing(&source) {
            return Err(Error::FilesystemIo {
              path: candidate,
              source,
            });
          }
        }
      }
    }

    Ok(matches)
  }

  pub(crate) fn parse(text: &str) -> Result<Self, ParseError> {
    Parser::parse(text)
  }
}
