use super::*;

pub(crate) struct Completer<'a> {
  config: Config,
  current: &'a str,
  justfile: Justfile,
  prefix: Option<String>,
}

impl<'a> Completer<'a> {
  fn candidate(&self, name: String, doc: Option<&String>) -> Option<CompletionCandidate> {
    name
      .starts_with(self.current)
      .then(|| CompletionCandidate::new(name).help(doc.map(Into::into)))
  }

  fn candidate_modules(&self) -> Vec<CompletionCandidate> {
    let mut candidates = Vec::new();

    for module in self.justfile.visible_modules_recursive(&self.config) {
      let path = module.module_path.to_string();

      if path.starts_with(self.current) {
        candidates.push(CompletionCandidate::new(path).help(module.doc.as_ref().map(Into::into)));
      }
    }

    if self.config.complete_aliases {
      for (alias, modulepath) in self.justfile.visible_module_aliases_recursive(&self.config) {
        let name = modulepath.join(alias.name.lexeme()).to_string();
        if name.starts_with(self.current) {
          candidates.push(
            CompletionCandidate::new(name).help(
              self
                .justfile
                .submodule(&alias.target)
                .and_then(|module| module.doc.as_ref())
                .map(Into::into),
            ),
          );
        }
      }
    }

    candidates
  }

  fn candidate_recipes(&self) -> Vec<CompletionCandidate> {
    let mut candidates = Vec::new();

    for recipe in self.justfile.visible_recipes_recursive(&self.config) {
      let path = self.with_prefix(recipe.recipe_path());

      if path.starts_with(self.current) {
        candidates.push(CompletionCandidate::new(path).help(recipe.doc.as_ref().map(Into::into)));
      }
    }

    if self.config.complete_aliases {
      for (alias, modulepath) in self.justfile.visible_aliases_recursive(&self.config) {
        let name = self.with_prefix(&modulepath.join(alias.name.lexeme()));
        if name.starts_with(self.current) {
          candidates
            .push(CompletionCandidate::new(name).help(alias.target.doc.as_ref().map(Into::into)));
        }
      }
    }

    candidates
  }

  fn candidate_recipes_and_modules(&self) -> Vec<CompletionCandidate> {
    let mut candidates = Vec::new();

    for module in
      iter::once(&self.justfile).chain(self.justfile.visible_modules_recursive(&self.config))
    {
      if module.name.is_some()
        && let Some(candidate) = self.candidate(module.module_path.to_string(), module.doc.as_ref())
      {
        candidates.push(candidate);
      }

      candidates.extend(
        module
          .visible_recipes(&self.config)
          .into_iter()
          .filter_map(|recipe| {
            self.candidate(recipe.recipe_path().to_string(), recipe.doc.as_ref())
          }),
      );

      if self.config.complete_aliases {
        candidates.extend(
          module
            .recipe_aliases
            .values()
            .filter(|alias| alias.is_visible(&self.config))
            .filter_map(|alias| {
              self.candidate(
                module.module_path.join(alias.name.lexeme()).to_string(),
                alias.target.doc.as_ref(),
              )
            }),
        );

        candidates.extend(
          module
            .module_aliases
            .values()
            .filter(|alias| alias.is_visible(&self.config))
            .filter_map(|alias| {
              self.candidate(
                module.module_path.join(alias.name.lexeme()).to_string(),
                self
                  .justfile
                  .submodule(&alias.target)
                  .and_then(|module| module.doc.as_ref()),
              )
            }),
        );
      }
    }

    candidates
  }

  pub(crate) fn complete_argument(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(completer) = Completer::new(current) else {
      return Vec::new();
    };

    let mut candidates = completer.candidate_recipes();

    for (name, binding) in &completer.justfile.assignments {
      if !binding.private && name.starts_with(completer.current) {
        candidates.push(CompletionCandidate::new(format!("{name}=")));
      }
    }

    candidates.extend(PathCompleter::any().complete(current));

    candidates
  }

  pub(crate) fn complete_group(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(completer) = Completer::new(current) else {
      return Vec::new();
    };

    completer
      .justfile
      .visible_groups(&completer.config)
      .into_iter()
      .filter(|group| group.starts_with(completer.current))
      .map(CompletionCandidate::new)
      .collect()
  }

  pub(crate) fn complete_module(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(completer) = Completer::new(current) else {
      return Vec::new();
    };

    completer.candidate_modules()
  }

  pub(crate) fn complete_recipe(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(completer) = Completer::new(current) else {
      return Vec::new();
    };

    completer.candidate_recipes()
  }

  pub(crate) fn complete_recipe_or_module(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(completer) = Completer::new(current) else {
      return Vec::new();
    };

    completer.candidate_recipes_and_modules()
  }

  pub(crate) fn complete_variable(current: &OsStr) -> Vec<CompletionCandidate> {
    let Some(completer) = Completer::new(current) else {
      return Vec::new();
    };

    completer
      .justfile
      .assignments
      .into_iter()
      .filter(|(name, binding)| !binding.private && name.starts_with(completer.current))
      .map(|(name, _)| CompletionCandidate::new(name))
      .collect()
  }

  fn config() -> Option<(Config, Option<String>)> {
    let mut args = env::args_os().collect::<Vec<OsString>>();

    args.drain(1..3);

    let index = env::var("_CLAP_COMPLETE_INDEX")
      .ok()
      .and_then(|index| index.parse::<usize>().ok())
      .unwrap_or(args.len() - 1);

    let with_current = Self::parse(args.clone());

    if (1..args.len()).contains(&index) {
      args.remove(index);
    }

    let without_current = Self::parse(args);

    match (with_current, without_current) {
      (Some(with_current), Some(without_current)) => {
        let prefix = Self::prefix(&with_current, &without_current);
        Some((with_current, prefix))
      }
      (Some(with_current), None) => Some((with_current, None)),
      (None, Some(without_current)) => Some((without_current, None)),
      (None, None) => None,
    }
  }

  fn parse(args: Vec<OsString>) -> Option<Config> {
    let matches = Arguments::command()
      .ignore_errors(true)
      .try_get_matches_from(args)
      .ok()?;

    let arguments = Arguments::from_arg_matches(&matches).ok()?;

    Config::from_arguments(arguments).ok()
  }

  fn new(current: &'a OsStr) -> Option<Self> {
    Self::try_new(current.to_str()?).ok()
  }

  fn prefix(with_current: &Config, without_current: &Config) -> Option<String> {
    if with_current.search_config == without_current.search_config {
      return None;
    }

    let SearchConfig::FromSearchDirectory { search_directory } = &with_current.search_config else {
      return None;
    };

    if !search_directory.as_str().ends_with('/') {
      return None;
    }

    Some(search_directory.to_string())
  }

  fn try_new(current: &'a str) -> RunResult<Self> {
    let (config, prefix) = if let Some(config) = Self::config() {
      config
    } else {
      (Config::new()?, None)
    };

    let search = Search::search(&config)?;

    let compilation = Compiler::compile(&config, &search.justfile)?;

    Ok(Completer {
      config,
      current,
      justfile: compilation.justfile,
      prefix,
    })
  }

  fn with_prefix(&self, path: &Modulepath) -> String {
    if let Some(prefix) = &self.prefix {
      format!("{prefix}{path}")
    } else {
      path.to_string()
    }
  }
}
