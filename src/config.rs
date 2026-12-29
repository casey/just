use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Config {
  pub(crate) alias_style: AliasStyle,
  pub(crate) allow_missing: bool,
  pub(crate) ceiling: Option<Utf8PathBuf>,
  pub(crate) check: bool,
  pub(crate) color: Color,
  pub(crate) command_color: Option<nu_ansi_term::Color>,
  pub(crate) complete_aliases: bool,
  pub(crate) cygpath: Utf8PathBuf,
  pub(crate) default_list: bool,
  pub(crate) dotenv_command: Vec<String>,
  pub(crate) dotenv_error_context: bool,
  pub(crate) dotenv_filename: Vec<String>,
  pub(crate) dotenv_path: Vec<String>,
  pub(crate) dry_run: bool,
  pub(crate) explain: bool,
  pub(crate) global_fallback_justfile: Option<Utf8PathBuf>,
  pub(crate) groups: Vec<String>,
  pub(crate) highlight: bool,
  pub(crate) include_private: bool,
  pub(crate) indentation: Option<Indentation>,
  pub(crate) invocation_directory: Utf8PathBuf,
  pub(crate) jobs: Option<NonZeroU64>,
  pub(crate) justfile_names: Option<Vec<String>>,
  pub(crate) list_heading: String,
  pub(crate) list_prefix: String,
  pub(crate) list_submodules: bool,
  pub(crate) load_dotenv: bool,
  pub(crate) no_aliases: bool,
  pub(crate) no_cache: bool,
  pub(crate) no_dependencies: bool,
  pub(crate) one: bool,
  pub(crate) overrides: BTreeMap<(Modulepath, String), String>,
  pub(crate) search_config: SearchConfig,
  pub(crate) shell: Option<String>,
  pub(crate) shell_args: Option<Vec<String>>,
  pub(crate) shell_command: bool,
  pub(crate) subcommand: Subcommand,
  pub(crate) tempdir: Option<Utf8PathBuf>,
  pub(crate) time: bool,
  pub(crate) timestamp: bool,
  pub(crate) timestamp_format: String,
  pub(crate) unsorted: bool,
  pub(crate) unstable: bool,
  pub(crate) verbosity: Verbosity,
  pub(crate) yes: bool,
}

impl Config {
  pub(crate) fn new() -> ConfigResult<Self> {
    Ok(Self {
      alias_style: AliasStyle::Right,
      allow_missing: false,
      ceiling: None,
      check: false,
      color: Color::default(),
      command_color: None,
      complete_aliases: false,
      cygpath: Arguments::DEFAULT_CYGPATH.into(),
      default_list: false,
      dotenv_command: Vec::new(),
      dotenv_error_context: false,
      dotenv_filename: Vec::new(),
      dotenv_path: Vec::new(),
      dry_run: false,
      explain: false,
      global_fallback_justfile: None,
      groups: Vec::new(),
      highlight: true,
      include_private: false,
      indentation: None,
      invocation_directory: dir::current_directory()?,
      jobs: None,
      justfile_names: None,
      list_heading: Arguments::DEFAULT_LIST_HEADING.into(),
      list_prefix: Arguments::DEFAULT_LIST_PREFIX.into(),
      list_submodules: false,
      load_dotenv: true,
      no_aliases: false,
      no_cache: false,
      no_dependencies: false,
      one: false,
      overrides: BTreeMap::new(),
      search_config: SearchConfig::FromInvocationDirectory,
      shell: None,
      shell_args: None,
      shell_command: false,
      subcommand: Subcommand::Run {
        arguments: Vec::new(),
      },
      tempdir: None,
      time: false,
      timestamp: false,
      timestamp_format: Arguments::DEFAULT_TIMESTAMP_FORMAT.into(),
      unsorted: false,
      unstable: false,
      verbosity: Verbosity::Taciturn,
      yes: false,
    })
  }

  fn parse_modulepath(values: &[String]) -> ConfigResult<Modulepath> {
    let path = values.iter().map(String::as_str).collect::<Vec<&str>>();

    let path = if path.len() == 1 && path[0].contains(' ') {
      path[0].split_whitespace().collect::<Vec<&str>>()
    } else {
      path
    };

    path
      .as_slice()
      .try_into()
      .map_err(|()| ConfigError::ModulePath {
        path: values.to_vec(),
      })
  }

  fn search_config(arguments: &Arguments, positional: &Positional) -> ConfigResult<SearchConfig> {
    let justfile = arguments.justfile.clone();

    let working_directory = arguments.working_directory.clone();

    if let Some(search_directory) = positional.search_directory.as_ref().map(Utf8PathBuf::from) {
      if arguments.global_justfile || justfile.is_some() || working_directory.is_some() {
        return Err(ConfigError::SearchDirConflict);
      }
      Ok(SearchConfig::FromSearchDirectory { search_directory })
    } else if arguments.global_justfile {
      Ok(SearchConfig::GlobalJustfile)
    } else {
      match (justfile, working_directory) {
        (None, None) => Ok(SearchConfig::FromInvocationDirectory),
        (Some(justfile), working_directory) => {
          if justfile == Utf8Path::new("-") {
            Ok(SearchConfig::FromStandardInput { working_directory })
          } else if let Some(working_directory) = working_directory {
            Ok(SearchConfig::WithJustfileAndWorkingDirectory {
              justfile,
              working_directory,
            })
          } else {
            Ok(SearchConfig::WithJustfile { justfile })
          }
        }
        (None, Some(working_directory)) => {
          Ok(SearchConfig::FromWorkingDirectory { working_directory })
        }
      }
    }
  }

  fn parse_override(path: &str) -> ConfigResult<(Modulepath, String)> {
    let mut path = Modulepath::try_from([path].as_slice())
      .map_err(|()| ConfigError::OverridePath { path: path.into() })?;

    let name = path.components.pop().unwrap();

    Ok((path, name))
  }

  fn subcommand(arguments: &Arguments, positional: &Positional) -> ConfigResult<Subcommand> {
    if arguments.subcommand.changelog {
      Ok(Subcommand::Changelog)
    } else if arguments.subcommand.choose {
      Ok(Subcommand::Choose {
        chooser: arguments.chooser.clone(),
      })
    } else if arguments.subcommand.clean.is_some() {
      Ok(Subcommand::Clean {
        path: if positional.arguments.is_empty() {
          None
        } else {
          Some(Self::parse_modulepath(&positional.arguments)?)
        },
      })
    } else if let Some(mut command) = arguments.subcommand.command.clone() {
      Ok(Subcommand::Command {
        binary: command.remove(0),
        arguments: command,
      })
    } else if let Some(shell) = arguments.subcommand.completions {
      Ok(Subcommand::Completions { shell })
    } else if arguments.subcommand.dump {
      Ok(Subcommand::Dump {
        format: arguments.dump_format,
      })
    } else if arguments.subcommand.edit {
      Ok(Subcommand::Edit)
    } else if arguments.subcommand.evaluate {
      let path = if positional.arguments.is_empty() {
        Modulepath::default()
      } else if positional.arguments.len() == 1 {
        Self::parse_modulepath(&positional.arguments)?
      } else {
        return Err(ConfigError::SubcommandArguments {
          subcommand: "evaluate",
          arguments: positional.arguments.iter().skip(1).cloned().collect(),
        });
      };

      Ok(Subcommand::Evaluate {
        format: arguments.evaluate_format,
        path,
      })
    } else if arguments.subcommand.fmt {
      Ok(Subcommand::Format)
    } else if let Some(files) = &arguments.subcommand.fmt_files {
      Ok(Subcommand::FormatFiles {
        files: files.clone(),
      })
    } else if arguments.subcommand.groups {
      Ok(Subcommand::Groups)
    } else if arguments.subcommand.init {
      Ok(Subcommand::Init)
    } else if arguments.subcommand.json {
      Ok(Subcommand::Dump {
        format: DumpFormat::Json,
      })
    } else if arguments.subcommand.list.is_some() {
      Ok(Subcommand::List {
        path: Self::parse_modulepath(&positional.arguments)?,
      })
    } else if arguments.subcommand.man {
      Ok(Subcommand::Man)
    } else if let Some(request) = arguments.subcommand.request.as_deref() {
      Ok(Subcommand::Request {
        request: serde_json::from_str(request).context(config_error::RequestParse)?,
      })
    } else if arguments.subcommand.show.is_some() {
      Ok(Subcommand::Show {
        path: Self::parse_modulepath(&positional.arguments)?,
      })
    } else if arguments.subcommand.summary {
      Ok(Subcommand::Summary)
    } else if arguments.subcommand.usage.is_some() {
      Ok(Subcommand::Usage {
        path: Self::parse_modulepath(&positional.arguments)?,
      })
    } else if arguments.subcommand.variables {
      Ok(Subcommand::Variables)
    } else {
      Ok(Subcommand::Run {
        arguments: positional.arguments.clone(),
      })
    }
  }

  pub(crate) fn from_arguments(arguments: Arguments) -> ConfigResult<Self> {
    let mut overrides = BTreeMap::new();
    let mut values = arguments.set.iter();
    while let Some(path) = values.next() {
      overrides.insert(
        Self::parse_override(path)?,
        values
          .next()
          .ok_or_else(|| ConfigError::internal(format!("--set for `{path}` did not have value")))?
          .into(),
      );
    }

    let positional = Positional::from_values(
      arguments
        .subcommand
        .list
        .as_deref()
        .or(arguments.subcommand.clean.as_deref())
        .or(arguments.subcommand.show.as_deref())
        .or(arguments.subcommand.usage.as_deref())
        .unwrap_or(arguments.arguments.as_slice())
        .iter()
        .map(String::as_str),
    );

    for (path, value) in &positional.overrides {
      overrides.insert(Self::parse_override(path)?, value.into());
    }

    let search_config = Self::search_config(&arguments, &positional)?;

    let format_overrides = || {
      overrides
        .iter()
        .map(|((path, key), value)| format!("{}={value}", path.join(key)))
        .collect()
    };

    let subcommand = Self::subcommand(&arguments, &positional)?;

    let unexpected_overrides = !subcommand.takes_overrides() && !overrides.is_empty();

    let unexpected_arguments = !subcommand.takes_arguments() && !positional.arguments.is_empty();

    match (unexpected_overrides, unexpected_arguments) {
      (false, false) => {}
      (true, false) => {
        return Err(ConfigError::SubcommandOverrides {
          subcommand: subcommand.name(),
          overrides: format_overrides(),
        });
      }
      (false, true) => {
        return Err(ConfigError::SubcommandArguments {
          arguments: positional.arguments,
          subcommand: subcommand.name(),
        });
      }
      (true, true) => {
        return Err(ConfigError::SubcommandOverridesAndArguments {
          arguments: positional.arguments,
          subcommand: subcommand.name(),
          overrides: format_overrides(),
        });
      }
    }

    let unstable = arguments.unstable || subcommand == Subcommand::Summary;

    Ok(Self {
      alias_style: arguments.alias_style,
      allow_missing: arguments.allow_missing,
      ceiling: arguments.ceiling,
      check: arguments.check,
      color: Color::new(arguments.indentation.unwrap_or_default(), arguments.color),
      command_color: arguments.command_color.map(CommandColor::into),
      complete_aliases: arguments.complete_aliases,
      cygpath: arguments.cygpath,
      default_list: arguments.default_list,
      dotenv_command: arguments.dotenv_command,
      dotenv_error_context: arguments.dotenv_error_context,
      dotenv_filename: arguments.dotenv_filename,
      dotenv_path: arguments.dotenv_path,
      dry_run: arguments.dry_run,
      explain: arguments.explain,
      global_fallback_justfile: arguments.global_fallback_justfile,
      groups: arguments.group,
      highlight: !arguments.no_highlight,
      include_private: arguments.include_private,
      indentation: arguments.indentation,
      invocation_directory: dir::current_directory()?,
      jobs: arguments.jobs,
      justfile_names: arguments.justfile_names,
      list_heading: arguments.list_heading,
      list_prefix: arguments.list_prefix,
      list_submodules: arguments.list_submodules,
      load_dotenv: !arguments.no_dotenv,
      no_aliases: arguments.no_aliases,
      no_cache: arguments.no_cache,
      no_dependencies: arguments.no_deps,
      one: arguments.one,
      overrides,
      search_config,
      shell: arguments.shell,
      shell_args: if arguments.clear_shell_args {
        Some(Vec::new())
      } else if arguments.shell_arg.is_empty() {
        None
      } else {
        Some(arguments.shell_arg)
      },
      shell_command: arguments.shell_command,
      subcommand,
      tempdir: arguments.tempdir,
      time: arguments.time,
      timestamp: arguments.timestamp,
      timestamp_format: arguments.timestamp_format,
      unsorted: arguments.unsorted,
      unstable,
      verbosity: if arguments.quiet {
        Verbosity::Quiet
      } else {
        Verbosity::from_flag_occurrences(arguments.verbose)
      },
      yes: arguments.yes,
    })
  }

  pub(crate) fn command_color_stderr(&self) -> Color {
    if self.highlight {
      self.color.command(self.command_color)
    } else {
      self.color
    }
    .stderr()
  }

  pub(crate) fn require_unstable(
    &self,
    justfile: &Justfile,
    unstable_feature: UnstableFeature,
  ) -> RunResult {
    if self.unstable || justfile.settings.unstable {
      Ok(())
    } else {
      Err(Error::UnstableFeature { unstable_feature })
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    clap::error::{ContextKind, ContextValue},
    pretty_assertions::assert_eq,
  };

  macro_rules! test {
    {
      name: $name:ident,
      args: [$($arg:expr),*],
      $(color: $color:expr,)?
      $(dry_run: $dry_run:expr,)?
      $(dump_format: $dump_format:expr,)?
      $(global_fallback_justfile: $global_fallback_justfile:expr,)?
      $(highlight: $highlight:expr,)?
      $(no_cache: $no_cache:expr,)?
      $(no_dependencies: $no_dependencies:expr,)?
      $(overrides: $overrides:expr,)?
      $(search_config: $search_config:expr,)?
      $(shell: $shell:expr,)?
      $(shell_args: $shell_args:expr,)?
      $(subcommand: $subcommand:expr,)?
      $(unsorted: $unsorted:expr,)?
      $(unstable: $unstable:expr,)?
      $(verbosity: $verbosity:expr,)?
    } => {
      #[test]
      fn $name() {
        let arguments = &[
          "just",
          $($arg,)*
        ];

        let want = Config {
          $(color: $color,)?
          $(dry_run: $dry_run,)?
          $(dump_format: $dump_format,)?
          $(global_fallback_justfile: $global_fallback_justfile,)?
          $(highlight: $highlight,)?
          $(no_cache: $no_cache,)?
          $(no_dependencies: $no_dependencies,)?
          $(overrides: $overrides,)?
          $(search_config: $search_config,)?
          $(shell: $shell,)?
          $(shell_args: $shell_args,)?
          $(subcommand: $subcommand,)?
          $(unsorted: $unsorted,)?
          $(unstable: $unstable,)?
          $(verbosity: $verbosity,)?
          ..testing::config(&[])
        };

        test(arguments, want);
      }
    }
  }

  #[track_caller]
  fn test(arguments: &[&str], want: Config) {
    let arguments = Arguments::try_parse_from(arguments).expect("argument parsing failed");
    let have = Config::from_arguments(arguments).expect("config parsing failed");
    assert_eq!(have, want);
  }

  macro_rules! error {
    {
      name: $name:ident,
      args: [$($arg:expr),*],
    } => {
      #[test]
      fn $name() {
        let arguments = &[
          "just",
          $($arg,)*
        ];

        Arguments::try_parse_from(arguments).expect_err("Expected clap error");
      }
    };
    {
      name: $name:ident,
      args: [$($arg:expr),*],
      error: $error:pat,
      $(check: $check:block,)?
    } => {
      #[test]
      fn $name() {
        let arguments = &[
          "just",
          $($arg,)*
        ];

        let arguments =
          Arguments::try_parse_from(arguments).expect("Matching fails");

        match Config::from_arguments(arguments).expect_err("config parsing succeeded") {
          $error => { $($check)? }
          other => panic!("Unexpected config error: {other}"),
        }
      }
    }
  }

  macro_rules! error_matches {
    (
      name: $name:ident,
      args: [$($arg:expr),*],
      error: $error:pat,
      $(check: $check:block,)?
    ) => {
      #[test]
      fn $name() {
        let arguments = &[
          "just",
          $($arg,)*
        ];

        match Arguments::try_parse_from(arguments) {
          Err($error) => { $($check)? }
          other => panic!("Unexpected result from get matches: {other:?}")
        }
      }
    };
  }

  macro_rules! map {
    {} => {
      BTreeMap::new()
    };
    {
      $($key:literal : $value:literal),* $(,)?
    } => {
      {
        let mut map: BTreeMap<(Modulepath, String), String> = BTreeMap::new();
        $(
          map.insert((Modulepath::default(), $key.to_owned()), $value.to_owned());
        )*
        map
      }
    }
  }

  test! {
    name: default_config,
    args: [],
  }

  test! {
    name: color_default,
    args: [],
    color: Color::auto(),
  }

  test! {
    name: color_never,
    args: ["--color", "never"],
    color: Color::never(),
  }

  test! {
    name: color_always,
    args: ["--color", "always"],
    color: Color::always(),
  }

  test! {
    name: color_auto,
    args: ["--color", "auto"],
    color: Color::auto(),
  }

  error! {
    name: color_bad_value,
    args: ["--color", "foo"],
  }

  test! {
    name: dry_run_default,
    args: [],
    dry_run: false,
  }

  test! {
    name: dry_run_long,
    args: ["--dry-run"],
    dry_run: true,
  }

  test! {
    name: dry_run_short,
    args: ["-n"],
    dry_run: true,
  }

  error! {
    name: dry_run_quiet,
    args: ["--dry-run", "--quiet"],
  }

  test! {
    name: highlight_default,
    args: [],
    highlight: true,
  }

  test! {
    name: highlight_yes,
    args: ["--highlight"],
    highlight: true,
  }

  test! {
    name: highlight_no,
    args: ["--no-highlight"],
    highlight: false,
  }

  test! {
    name: highlight_no_yes,
    args: ["--no-highlight", "--highlight"],
    highlight: true,
  }

  test! {
    name: highlight_no_yes_no,
    args: ["--no-highlight", "--highlight", "--no-highlight"],
    highlight: false,
  }

  test! {
    name: highlight_yes_no,
    args: ["--highlight", "--no-highlight"],
    highlight: false,
  }

  test! {
    name: no_cache,
    args: ["--no-cache"],
    no_cache: true,
  }

  test! {
    name: no_deps,
    args: ["--no-deps"],
    no_dependencies: true,
  }

  test! {
    name: no_dependencies,
    args: ["--no-dependencies"],
    no_dependencies: true,
  }

  test! {
    name: unsorted_default,
    args: [],
    unsorted: false,
  }

  test! {
    name: unsorted_long,
    args: ["--unsorted"],
    unsorted: true,
  }

  test! {
    name: unsorted_short,
    args: ["-u"],
    unsorted: true,
  }

  test! {
    name: quiet_default,
    args: [],
    verbosity: Verbosity::Taciturn,
  }

  test! {
    name: quiet_long,
    args: ["--quiet"],
    verbosity: Verbosity::Quiet,
  }

  test! {
    name: quiet_short,
    args: ["-q"],
    verbosity: Verbosity::Quiet,
  }

  error! {
    name: dotenv_both_filename_and_path,
    args: ["--dotenv-filename", "foo", "--dotenv-path", "bar"],
  }

  error! {
    name: dotenv_command_conflicts_with_filename,
    args: ["--dotenv-command", "foo", "--dotenv-filename", "bar"],
  }

  error! {
    name: dotenv_command_conflicts_with_path,
    args: ["--dotenv-command", "foo", "--dotenv-path", "bar"],
  }

  error! {
    name: dotenv_command_conflicts_with_no_dotenv,
    args: ["--dotenv-command", "foo", "--no-dotenv"],
  }

  test! {
    name: set_default,
    args: [],
    overrides: map!(),
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: set_one,
    args: ["--set", "foo", "bar"],
    overrides: map!{"foo": "bar"},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: set_empty,
    args: ["--set", "foo", ""],
    overrides: map!{"foo": ""},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: set_two,
    args: ["--set", "foo", "bar", "--set", "bar", "baz"],
    overrides: map!{"foo": "bar", "bar": "baz"},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: set_override,
    args: ["--set", "foo", "bar", "--set", "foo", "baz"],
    overrides: map!{"foo": "baz"},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  error! {
    name: set_bad,
    args: ["--set", "foo"],
  }

  test! {
    name: shell_default,
    args: [],
    shell: None,
    shell_args: None,
  }

  test! {
    name: shell_set,
    args: ["--shell", "tclsh"],
    shell: Some("tclsh".to_owned()),
  }

  test! {
    name: shell_args_set,
    args: ["--shell-arg", "hello"],
    shell: None,
    shell_args: Some(vec!["hello".into()]),
  }

  test! {
    name: verbosity_default,
    args: [],
    verbosity: Verbosity::Taciturn,
  }

  test! {
    name: verbosity_long,
    args: ["--verbose"],
    verbosity: Verbosity::Loquacious,
  }

  test! {
    name: verbosity_loquacious,
    args: ["-v"],
    verbosity: Verbosity::Loquacious,
  }

  test! {
    name: verbosity_grandiloquent,
    args: ["-v", "-v"],
    verbosity: Verbosity::Grandiloquent,
  }

  test! {
    name: verbosity_great_grandiloquent,
    args: ["-v", "-v", "-v"],
    verbosity: Verbosity::Grandiloquent,
  }

  test! {
    name: subcommand_default,
    args: [],
    overrides: map!{},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  error! {
    name: subcommand_conflict_changelog,
    args: ["--list", "--changelog"],
  }

  error! {
    name: subcommand_conflict_summary,
    args: ["--list", "--summary"],
  }

  error! {
    name: subcommand_conflict_dump,
    args: ["--list", "--dump"],
  }

  error! {
    name: subcommand_conflict_fmt,
    args: ["--list", "--fmt"],
  }

  error! {
    name: subcommand_conflict_init,
    args: ["--list", "--init"],
  }

  error! {
    name: subcommand_conflict_evaluate,
    args: ["--list", "--evaluate"],
  }

  error! {
    name: subcommand_conflict_show,
    args: ["--list", "--show"],
  }

  error! {
    name: subcommand_conflict_completions,
    args: ["--list", "--completions"],
  }

  error! {
    name: subcommand_conflict_variables,
    args: ["--list", "--variables"],
  }

  error! {
    name: subcommand_conflict_choose,
    args: ["--list", "--choose"],
  }

  test! {
    name: subcommand_completions,
    args: ["--completions", "bash"],
    subcommand: Subcommand::Completions{ shell: Shell::Bash },
  }

  test! {
    name: subcommand_completions_uppercase,
    args: ["--completions", "BASH"],
    subcommand: Subcommand::Completions{ shell: Shell::Bash },
  }

  error! {
    name: subcommand_completions_invalid,
    args: ["--completions", "monstersh"],
  }

  test! {
    name: subcommand_dump,
    args: ["--dump"],
    subcommand: Subcommand::Dump { format: DumpFormat::Just },
  }

  test! {
    name: subcommand_json,
    args: ["--json"],
    subcommand: Subcommand::Dump { format: DumpFormat::Json },
  }

  test! {
    name: subcommand_edit,
    args: ["--edit"],
    subcommand: Subcommand::Edit,
  }

  test! {
    name: subcommand_evaluate,
    args: ["--evaluate"],
    overrides: map!{},
    subcommand: Subcommand::Evaluate {
      format: EvaluateFormat::Just,
      path: Modulepath::default(),
    },
  }

  test! {
    name: subcommand_evaluate_overrides,
    args: ["--evaluate", "x=y"],
    overrides: map!{"x": "y"},
    subcommand: Subcommand::Evaluate {
      format: EvaluateFormat::Just,
      path: Modulepath::default(),
    },
  }

  test! {
    name: subcommand_evaluate_overrides_with_argument,
    args: ["--evaluate", "x=y", "foo"],
    overrides: map!{"x": "y"},
    subcommand: Subcommand::Evaluate {
      format: EvaluateFormat::Just,
      path: Modulepath::try_from(["foo"].as_slice()).unwrap(),
    },
  }

  test! {
    name: subcommand_list_long,
    args: ["--list"],
    subcommand: Subcommand::List { path: Modulepath::default() },
  }

  test! {
    name: subcommand_list_short,
    args: ["-l"],
    subcommand: Subcommand::List { path: Modulepath::default() },
  }

  test! {
    name: subcommand_list_arguments,
    args: ["--list", "bar"],
    subcommand: Subcommand::List { path: Modulepath::try_from(["bar"].as_slice()).unwrap() },
  }

  test! {
    name: subcommand_show_long,
    args: ["--show", "build"],
    subcommand: Subcommand::Show { path: Modulepath::try_from(["build"].as_slice()).unwrap() },
  }

  test! {
    name: subcommand_show_short,
    args: ["-s", "build"],
    subcommand: Subcommand::Show { path: Modulepath::try_from(["build"].as_slice()).unwrap() },
  }

  test! {
    name: subcommand_show_multiple_args,
    args: ["--show", "foo", "bar"],
    subcommand: Subcommand::Show {
      path: Modulepath::try_from(["foo", "bar"].as_slice()).unwrap(),
    },
  }

  test! {
    name: subcommand_list_search_directory,
    args: ["--list", ".."],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from(".."),
    },
    subcommand: Subcommand::List { path: Modulepath::default() },
  }

  test! {
    name: subcommand_show_search_directory,
    args: ["--show", "../foo"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from("../"),
    },
    subcommand: Subcommand::Show { path: Modulepath::try_from(["foo"].as_slice()).unwrap() },
  }

  test! {
    name: subcommand_usage_search_directory,
    args: ["--usage", "foo/bar"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from("foo/"),
    },
    subcommand: Subcommand::Usage { path: Modulepath::try_from(["bar"].as_slice()).unwrap() },
  }

  test! {
    name: subcommand_summary,
    args: ["--summary"],
    subcommand: Subcommand::Summary,
    unstable: true,
  }

  test! {
    name: arguments,
    args: ["foo", "bar"],
    overrides: map!{},
    subcommand: Subcommand::Run {
      arguments: vec![String::from("foo"), String::from("bar")],
    },
  }

  test! {
    name: overrides,
    args: ["foo=bar", "bar=baz"],
    overrides: map!{"foo": "bar", "bar": "baz"},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: overrides_empty,
    args: ["foo=", "bar="],
    overrides: map!{"foo": "", "bar": ""},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: overrides_override_sets,
    args: ["--set", "foo", "0", "--set", "bar", "1", "foo=bar", "bar=baz"],
    overrides: map!{"foo": "bar", "bar": "baz"},
    subcommand: Subcommand::Run {
      arguments: Vec::new(),
    },
  }

  test! {
    name: shell_args_default,
    args: [],
  }

  test! {
    name: shell_args_set_hyphen,
    args: ["--shell-arg", "--foo"],
    shell_args: Some(vec!["--foo".to_owned()]),
  }

  test! {
    name: shell_args_set_word,
    args: ["--shell-arg", "foo"],
    shell_args: Some(vec!["foo".to_owned()]),
  }

  test! {
    name: shell_args_set_multiple,
    args: ["--shell-arg", "foo", "--shell-arg", "bar"],
    shell_args: Some(vec!["foo".to_owned(), "bar".to_owned()]),

  }

  test! {
    name: shell_args_clear,
    args: ["--clear-shell-args"],
    shell_args: Some(Vec::new()),

  }

  test! {
    name: shell_args_clear_and_set,
    args: ["--clear-shell-args", "--shell-arg", "bar"],
    shell_args: Some(vec!["bar".to_owned()]),

  }

  test! {
    name: shell_args_set_and_clear,
    args: ["--shell-arg", "bar", "--clear-shell-args"],
    shell_args: Some(Vec::new()),

  }

  test! {
    name: shell_args_set_multiple_and_clear,
    args: ["--shell-arg", "bar", "--shell-arg", "baz", "--clear-shell-args"],
    shell_args: Some(Vec::new()),

  }

  test! {
    name: search_config_default,
    args: [],
    search_config: SearchConfig::FromInvocationDirectory,
  }

  test! {
    name: global_fallback_justfile,
    args: ["--global-fallback-justfile", "foo"],
    global_fallback_justfile: Some(Utf8PathBuf::from("foo")),
  }

  test! {
    name: search_config_from_working_directory_and_justfile,
    args: ["--working-directory", "foo", "--justfile", "bar"],
    search_config: SearchConfig::WithJustfileAndWorkingDirectory {
      justfile: Utf8PathBuf::from("bar"),
      working_directory: Utf8PathBuf::from("foo"),
    },
  }

  test! {
    name: search_config_from_working_directory,
    args: ["--working-directory", "foo"],
    search_config: SearchConfig::FromWorkingDirectory {
      working_directory: Utf8PathBuf::from("foo"),
    },
  }

  test! {
    name: search_config_justfile_long,
    args: ["--justfile", "foo"],
    search_config: SearchConfig::WithJustfile {
      justfile: Utf8PathBuf::from("foo"),
    },
  }

  test! {
    name: search_config_justfile_short,
    args: ["-f", "foo"],
    search_config: SearchConfig::WithJustfile {
      justfile: Utf8PathBuf::from("foo"),
    },
  }

  test! {
    name: search_config_justfile_stdin_long,
    args: ["--justfile", "-"],
    search_config: SearchConfig::FromStandardInput { working_directory: None },
  }

  test! {
    name: search_config_justfile_stdin_short,
    args: ["-f", "-"],
    search_config: SearchConfig::FromStandardInput { working_directory: None },
  }

  test! {
    name: search_config_justfile_stdin_with_working_directory,
    args: ["--justfile", "-", "--working-directory", "foo"],
    search_config: SearchConfig::FromStandardInput {
      working_directory: Some(Utf8PathBuf::from("foo")),
    },
  }

  test! {
    name: search_directory_parent,
    args: ["../"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from(".."),
    },
  }

  test! {
    name: search_directory_parent_with_recipe,
    args: ["../build"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from(".."),
    },
    subcommand: Subcommand::Run { arguments: vec!["build".to_owned()] },
  }

  test! {
    name: search_directory_child,
    args: ["foo/"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from("foo"),
    },
  }

  test! {
    name: search_directory_deep,
    args: ["foo/bar/"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from("foo/bar"),
    },
  }

  test! {
    name: search_directory_child_with_recipe,
    args: ["foo/build"],
    search_config: SearchConfig::FromSearchDirectory {
      search_directory: Utf8PathBuf::from("foo"),
    },
    subcommand: Subcommand::Run { arguments: vec!["build".to_owned()] },
  }

  error! {
    name: search_directory_conflict_justfile,
    args: ["--justfile", "bar", "foo/build"],
    error: ConfigError::SearchDirConflict,
  }

  error! {
    name: search_directory_conflict_working_directory,
    args: ["--justfile", "bar", "--working-directory", "baz", "foo/build"],
    error: ConfigError::SearchDirConflict,
  }

  error_matches! {
    name: completions_argument,
    args: ["--completions", "foo"],
    error: error,
    check: {
      assert_eq!(error.kind(), clap::error::ErrorKind::InvalidValue);
      assert_eq!(error.context().collect::<Vec<_>>(), vec![
        (
          ContextKind::InvalidArg,
          &ContextValue::String("--completions <SHELL>".into())),
        (
          ContextKind::InvalidValue,
          &ContextValue::String("foo".into()),
        ),
        (
          ContextKind::ValidValue,
          &ContextValue::Strings([
            "bash".into(),
            "elvish".into(),
            "fish".into(),
            "nushell".into(),
            "powershell".into(),
            "zsh".into()].into()
          ),
        ),
      ]);
    },
  }

  error! {
    name: changelog_arguments,
    args: ["--changelog", "bar"],
  }

  error! {
    name: dump_arguments,
    args: ["--dump", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "dump");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: edit_arguments,
    args: ["--edit", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "edit");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: fmt_arguments,
    args: ["--fmt", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "format");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: fmt_alias,
    args: ["--format", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "format");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: fmt_files_conflicts_with_arguments,
    args: ["--fmt-files", "foo", "--check", "bar"],
  }

  error! {
    name: fmt_files_overrides,
    args: ["--set", "foo", "bar", "--fmt-files", "baz"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "format-files");
      assert_eq!(overrides, vec!["foo=bar"]);
    },
  }

  test! {
    name: fmt_files,
    args: ["--fmt-files", "foo", "bar"],
    subcommand: Subcommand::FormatFiles {
      files: vec!["foo".into(), "bar".into()],
    },
  }

  test! {
    name: fmt_files_alias,
    args: ["--format-files", "foo"],
    subcommand: Subcommand::FormatFiles {
      files: vec!["foo".into()],
    },
  }

  error! {
    name: fmt_overrides,
    args: ["--set", "foo", "bar", "--fmt"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "format");
      assert_eq!(overrides, vec!["foo=bar"]);
    },
  }

  error! {
    name: init_arguments,
    args: ["--init", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "init");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: init_alias,
    args: ["--initialize", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "init");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: summary_arguments,
    args: ["--summary", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "summary");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: subcommand_overrides_and_arguments,
    args: ["--summary", "bar=baz", "bar"],
    error: ConfigError::SubcommandOverridesAndArguments { subcommand, arguments, overrides },
    check: {
      assert_eq!(subcommand, "summary");
      assert_eq!(overrides, vec!["bar=baz"]);
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: summary_overrides,
    args: ["--summary", "bar=baz"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "summary");
      assert_eq!(overrides, vec!["bar=baz"]);
    },
  }

  error! {
    name: choose_arguments,
    args: ["--choose", "bar"],
    error: ConfigError::SubcommandArguments { subcommand, arguments },
    check: {
      assert_eq!(subcommand, "choose");
      assert_eq!(arguments, &["bar"]);
    },
  }

  error! {
    name: clean_overrides,
    args: ["--clean", "bar=baz"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "clean");
      assert_eq!(overrides, vec!["bar=baz"]);
    },
  }

  error! {
    name: list_overrides,
    args: ["--list", "bar=baz"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "list");
      assert_eq!(overrides, vec!["bar=baz"]);
    },
  }

  error! {
    name: request_arguments,
    args: ["--request", r#"{"environment-variable":"foo"}"#, "bar"],
  }

  error! {
    name: request_overrides,
    args: ["--set", "bar", "baz", "--request", r#"{"environment-variable":"foo"}"#],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "request");
      assert_eq!(overrides, vec!["bar=baz"]);
    },
  }

  error! {
    name: show_overrides,
    args: ["--show", "bar=baz", "foo"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "show");
      assert_eq!(overrides, vec!["bar=baz"]);
    },
  }

  error! {
    name: usage_overrides,
    args: ["--usage", "bar=baz"],
    error: ConfigError::SubcommandOverrides { subcommand, overrides },
    check: {
      assert_eq!(subcommand, "usage");
      assert_eq!(overrides, vec!["bar=baz"]);
    },
  }

  #[test]
  fn default_config_matches_parsed_config() {
    assert_eq!(
      Config::new().unwrap(),
      Config::from_arguments(Arguments::try_parse_from(["just"]).unwrap()).unwrap()
    );
  }
}
