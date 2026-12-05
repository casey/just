use super::*;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)), context(suffix(false)))]
pub(crate) enum ConfigError {
  #[snafu(display(
    "internal config error, this may indicate a bug in just: {message} \
     consider filing an issue: https://github.com/casey/just/issues/new",
  ))]
  Internal { message: String },
  #[snafu(display("invalid module path `{}`", path.join(" ")))]
  ModulePath { path: Vec<String> },
  #[snafu(display("invalid override path `{path}`"))]
  OverridePath { path: String },
  #[snafu(transparent)]
  Path { source: PathError },
  #[snafu(display("failed to parse request: {source}"))]
  RequestParse { source: serde_json::Error },
  #[snafu(display(
    "path-prefixed recipes may not be used with `--global-justfile`, `--working-directory`, or \
    `--justfile`"
  ))]
  SearchDirConflict,
  #[snafu(display(
    "`--{subcommand}` used with unexpected {}: {}",
    Count::unnumbered("argument", arguments.len()),
    List::and_ticked(arguments)
  ))]
  SubcommandArguments {
    subcommand: &'static str,
    arguments: Vec<String>,
  },
  #[snafu(display(
      "`--{subcommand}` used with unexpected overrides: {}",
      List::and_ticked(overrides.iter()),
  ))]
  SubcommandOverrides {
    subcommand: &'static str,
    overrides: Vec<String>,
  },
  #[snafu(display(
      "`--{subcommand}` used with unexpected overrides: {}; and arguments: {}",
      List::and_ticked(overrides.iter()),
      List::and_ticked(arguments)))
  ]
  SubcommandOverridesAndArguments {
    subcommand: &'static str,
    overrides: Vec<String>,
    arguments: Vec<String>,
  },
}

impl ConfigError {
  pub(crate) fn internal(message: impl Into<String>) -> Self {
    Self::Internal {
      message: message.into(),
    }
  }
}
