use {
  super::*, assignment::Assignment, fragment::Fragment, parse_error_kind::ParseErrorKind,
  parser::Parser, value::Value,
};

pub(crate) use parse_error::ParseError;

mod assignment;
mod fragment;
mod parse_error;
mod parse_error_kind;
mod parser;
mod value;

pub(crate) fn load(
  config: &Config,
  justfile: &Justfile,
  working_directory: &Utf8Path,
) -> RunResult<BTreeMap<String, String>> {
  let settings = &justfile.settings;

  let commands = if config.dotenv_command.is_empty() || justfile.is_submodule() {
    settings.dotenv_command.elements()
  } else {
    &config.dotenv_command
  };

  if !commands.is_empty() {
    let mut dotenv = BTreeMap::new();

    if !settings.skip_commands(config) {
      for command in commands {
        dotenv.extend(load_from_command(
          command,
          config,
          settings,
          working_directory,
        )?);
      }
    }

    return Ok(dotenv);
  }

  if !settings.lists && (config.dotenv_filename.len() > 1 || config.dotenv_path.len() > 1) {
    return Err(Error::DotenvArgumentsRequireLists);
  }

  let filenames = if config.dotenv_filename.is_empty() {
    settings.dotenv_filename.clone()
  } else {
    config.dotenv_filename.clone().into()
  };

  let paths = if config.dotenv_path.is_empty() {
    settings.dotenv_path.clone()
  } else {
    config.dotenv_path.clone().into()
  };

  if !settings.dotenv_load
    && !settings.dotenv_override
    && !settings.dotenv_required
    && filenames.is_empty()
    && paths.is_empty()
  {
    return Ok(BTreeMap::new());
  }

  let mut dotenv = BTreeMap::new();
  let mut found = false;

  for path in paths {
    let path = working_directory.join(path);
    if let Some(map) = load_from_file(&path, settings)? {
      dotenv.extend(map);
      found = true;
    }
  }

  if found {
    return Ok(dotenv);
  }

  let filenames = if filenames.is_empty() {
    ".env".into()
  } else {
    filenames
  };

  for directory in working_directory.ancestors() {
    for filename in &filenames {
      if let Some(map) = load_from_file(&directory.join(filename), settings)? {
        dotenv.extend(map);
        found = true;
      }
    }

    if found {
      return Ok(dotenv);
    }
  }

  if settings.dotenv_required {
    Err(Error::DotenvRequired)
  } else {
    Ok(BTreeMap::new())
  }
}

fn load_from_command(
  command: &str,
  config: &Config,
  settings: &Settings,
  working_directory: &Utf8Path,
) -> RunResult<BTreeMap<String, String>> {
  let mut cmd = settings.shell_command(config);

  cmd
    .shell_arg(command)
    .current_dir(working_directory)
    .stdin(Stdio::inherit())
    .stderr(if config.verbosity.quiet() {
      Stdio::null()
    } else {
      Stdio::inherit()
    })
    .stdout(Stdio::piped());

  let output = cmd
    .output_guard_stdout()
    .map_err(|output_error| Error::DotenvCommand {
      command: command.into(),
      output_error,
    })?;

  read(working_directory, output.as_bytes(), settings)
}

fn load_from_file(
  path: &Utf8Path,
  settings: &Settings,
) -> RunResult<Option<BTreeMap<String, String>>> {
  if path.is_dir() {
    return Ok(None);
  }

  let Some(file) = filesystem::open_opt(path)? else {
    return Ok(None);
  };

  Ok(Some(read(path, file, settings)?))
}

pub(crate) fn read(
  path: &Utf8Path,
  reader: impl io::Read,
  settings: &Settings,
) -> RunResult<BTreeMap<String, String>> {
  let text = io::read_to_string(reader).map_err(|source| Error::FilesystemIo {
    path: path.into(),
    source,
  })?;

  let assignments = Parser::parse(&text).map_err(|source| Error::DotenvParse {
    source,
    path: path.into(),
  })?;

  evaluate(&assignments, settings.dotenv_override)
}

fn evaluate(
  assignments: &[Assignment],
  dotenv_override: bool,
) -> RunResult<BTreeMap<String, String>> {
  fn env_var(name: &str) -> RunResult<Option<String>> {
    match env::var(name) {
      Ok(text) => Ok(Some(text)),
      Err(err) => match err {
        env::VarError::NotPresent => Ok(None),
        env::VarError::NotUnicode(value) => Err(Error::EnvVarUnicode {
          name: name.into(),
          value,
        }),
      },
    }
  }

  let mut values = BTreeMap::<String, String>::new();

  for assignment in assignments {
    if !dotenv_override && env::var_os(assignment.key).is_some() {
      continue;
    }

    let mut value = String::new();

    for fragment in &assignment.value {
      match fragment {
        Fragment::Text(text) => value.push_str(text),
        Fragment::Variable(name) => {
          if dotenv_override && let Some(text) = values.get(name) {
            value.push_str(text);
          } else if let Some(text) = env_var(name)? {
            value.push_str(&text);
          } else if let Some(text) = values.get(name) {
            value.push_str(text);
          }
        }
      }
    }

    values.insert(assignment.key.into(), value);
  }

  Ok(values)
}
