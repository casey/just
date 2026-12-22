use super::*;

/// A recipe, e.g. `foo: bar baz`
#[derive(PartialEq, Debug, Clone, Serialize)]
pub(crate) struct Recipe<D = Dependency> {
  pub(crate) attributes: AttributeSet,
  pub(crate) body: Vec<Line>,
  pub(crate) dependencies: Vec<D>,
  pub(crate) doc: Option<String>,
  #[serde(skip)]
  pub(crate) file_depth: u32,
  #[serde(skip)]
  pub(crate) import_offsets: Vec<ImportOffset>,
  #[serde(skip)]
  pub(crate) module_path: Option<Modulepath>,
  pub(crate) name: Name,
  #[serde(skip)]
  pub(crate) number: Number,
  pub(crate) parameters: Vec<Parameter>,
  pub(crate) priors: usize,
  pub(crate) private: bool,
  pub(crate) quiet: bool,
  #[serde(rename = "namepath")]
  pub(crate) recipe_path: Option<Modulepath>,
  pub(crate) shebang: bool,
  #[serde(skip)]
  pub(crate) trailing_comment: Option<String>,
  #[serde(skip)]
  pub(crate) variable_references: HashSet<Number>,
}

impl<D> Recipe<D> {
  pub(crate) fn is_script(&self, settings: &Settings) -> bool {
    if self.attributes.contains(AttributeKind::Shell) {
      false
    } else {
      self.shebang || settings.default_script
    }
  }

  pub(crate) fn name(&self) -> &str {
    self.name.lexeme()
  }
}

impl Recipe {
  pub(crate) fn module_path(&self) -> &Modulepath {
    self.module_path.as_ref().unwrap()
  }

  pub(crate) fn recipe_path(&self) -> &Modulepath {
    self.recipe_path.as_ref().unwrap()
  }

  pub(crate) fn spaced_recipe_path(&self) -> String {
    self.recipe_path().to_string().replace("::", " ")
  }

  pub(crate) fn argument_range(&self, settings: &Settings) -> RangeInclusive<usize> {
    self.min_arguments()..=self.max_arguments(settings)
  }

  pub(crate) fn group_arguments(
    &self,
    arguments: &[DependencyArgument],
    settings: &Settings,
  ) -> Vec<Vec<DependencyArgument>> {
    let mut groups = Vec::new();
    let mut rest = arguments;

    for parameter in &self.parameters {
      let group = if parameter.kind.is_variadic() && !settings.lists {
        mem::take(&mut rest).into()
      } else if let Some(argument) = rest.first() {
        rest = &rest[1..];
        vec![argument.clone()]
      } else {
        Vec::new()
      };

      groups.push(group);
    }

    groups
  }

  pub(crate) fn min_arguments(&self) -> usize {
    self.parameters.iter().filter(|p| p.is_required()).count()
  }

  pub(crate) fn max_arguments(&self, settings: &Settings) -> usize {
    if !settings.lists && self.parameters.iter().any(|p| p.kind.is_variadic()) {
      usize::MAX - 1
    } else {
      self.parameters.len()
    }
  }

  pub(crate) fn line_number(&self) -> usize {
    self.name.line
  }

  pub(crate) fn confirm(&self, evaluator: &mut Evaluator<'_>) -> RunResult<bool> {
    if let Some(Attribute::Confirm(prompt)) = self.attributes.get(AttributeKind::Confirm) {
      if let Some(expression) = prompt {
        eprint!("{} ", evaluator.evaluate_value(expression)?.join());
      } else {
        eprint!("Run recipe `{}`? ", self.name);
      }
      let mut line = String::new();
      std::io::stdin()
        .read_line(&mut line)
        .map_err(|io_error| Error::GetConfirmation { io_error })?;
      let line = line.trim().to_lowercase();
      Ok(line == "y" || line == "yes")
    } else {
      Ok(true)
    }
  }

  pub(crate) fn check_can_be_default_recipe(&self) -> RunResult {
    let min_arguments = self.min_arguments();
    if min_arguments > 0 {
      return Err(Error::DefaultRecipeRequiresArguments {
        recipe: self.name.to_string(),
        min_arguments,
      });
    }

    Ok(())
  }

  fn continue_on(&self, signal: Signal) -> bool {
    let Some(Attribute::Continue(signals)) = self.attributes.get(AttributeKind::Continue) else {
      return false;
    };

    if signals.is_empty() {
      signal == Signal::Interrupt
    } else {
      signals.contains(&signal)
    }
  }

  pub(crate) fn is_parallel(&self) -> bool {
    self.attributes.contains(AttributeKind::Parallel)
  }

  pub(crate) fn is_public(&self) -> bool {
    !self.private && !self.attributes.private()
  }

  pub(crate) fn is_visible(&self, config: &Config) -> bool {
    config.include_private || self.is_public()
  }

  pub(crate) fn takes_positional_arguments(&self, settings: &Settings) -> bool {
    settings.positional_arguments || self.attributes.contains(AttributeKind::PositionalArguments)
  }

  pub(crate) fn change_directory(&self, settings: &Settings) -> bool {
    if self.attributes.contains(AttributeKind::WorkingDirectory) {
      return true;
    }

    if self.attributes.contains(AttributeKind::NoCd) {
      return false;
    }

    !settings.no_cd
  }

  fn print_exit_message(&self, settings: &Settings) -> bool {
    if self.attributes.contains(AttributeKind::ExitMessage) {
      true
    } else if settings.no_exit_message {
      false
    } else {
      !self.attributes.contains(AttributeKind::NoExitMessage)
    }
  }

  fn working_directory<'a>(
    &'a self,
    context: &'a ExecutionContext,
    evaluator: &mut Evaluator<'_>,
  ) -> RunResult<Option<Utf8PathBuf>> {
    if !self.change_directory(&context.module.settings) {
      return Ok(None);
    }

    let working_directory = context.working_directory();

    for attribute in &self.attributes {
      if let Attribute::WorkingDirectory(expression) = attribute {
        return Ok(Some(working_directory.join(&evaluator.evaluate_string(
          expression,
          StringContextKind::WorkingDirectoryAttribute,
          self.attributes.name(attribute),
        )?)));
      }
    }

    Ok(Some(working_directory))
  }

  fn dotenv(
    &self,
    context: &ExecutionContext,
    env: &BTreeMap<String, String>,
    is_dependency: bool,
    scope: &Scope,
  ) -> RunResult<Option<BTreeMap<String, String>>> {
    if !context.config.load_dotenv {
      return Ok(None);
    }

    let Some(attribute) = self.attributes.get(AttributeKind::Dotenv) else {
      return Ok(None);
    };

    let Attribute::Dotenv { path } = attribute else {
      unreachable!();
    };

    let evaluator = Evaluator::new(
      context,
      env.clone(),
      is_dependency,
      Some(self.name.clone()),
      scope,
    );

    let path = context.working_directory().join(evaluator.evaluate_string(
      path,
      StringContextKind::DotenvAttribute,
      self.attributes.name(attribute),
    )?);

    let text = filesystem::read_to_string(&path)?;

    let values = dotenv::parse(&path, &context.module.settings, &text)?;

    let mut dotenv = context.dotenv.clone();

    dotenv.extend(values);

    Ok(Some(dotenv))
  }

  fn no_quiet(&self) -> bool {
    self.attributes.contains(AttributeKind::NoQuiet)
  }

  fn timestamp_format(
    &self,
    config: &Config,
    evaluator: &mut Evaluator<'_>,
  ) -> RunResult<Option<String>> {
    if let Some(attribute) = self.attributes.get(AttributeKind::Timestamp) {
      let Attribute::Timestamp(format) = attribute else {
        unreachable!();
      };
      Ok(Some(
        format
          .as_ref()
          .map(|expression| {
            evaluator.evaluate_string(
              expression,
              StringContextKind::TimestampAttribute,
              self.attributes.name(attribute),
            )
          })
          .transpose()?
          .unwrap_or_else(|| config.timestamp_format.clone()),
      ))
    } else if config.timestamp {
      Ok(Some(config.timestamp_format.clone()))
    } else {
      Ok(None)
    }
  }

  pub(crate) fn run<'a>(
    &self,
    cache: &Cache,
    context: &ExecutionContext<'a>,
    env: &BTreeMap<String, String>,
    is_dependency: bool,
    jobs: &Semaphore,
    positional: &[String],
    scope: &Scope<'a>,
  ) -> RunResult {
    let _guard = jobs.acquire();

    let color = context.config.color.stderr().banner();
    let prefix = color.prefix();
    let suffix = color.suffix();

    if context.config.verbosity.loquacious() {
      eprintln!(
        "{prefix}===> running recipe `{}`...{suffix}",
        self.recipe_path(),
      );
    }

    if context.config.explain
      && let Some(doc) = self.doc()
    {
      eprintln!("{prefix}#### {doc}{suffix}");
    }

    let dotenv = self.dotenv(context, env, is_dependency, scope)?;

    let mut context = *context;

    if let Some(dotenv) = &dotenv {
      context.dotenv = dotenv;
    }

    let evaluator = Evaluator::new(
      &context,
      env.clone(),
      is_dependency,
      Some(self.name.clone()),
      scope,
    );

    let start = Instant::now();
    let result = if self.is_script(&context.module.settings) {
      self.run_script(cache, &context, env, evaluator, positional, scope)
    } else {
      self.run_shell(&context, env, evaluator, positional, scope)
    };
    let elapsed = start.elapsed();

    if context.config.time {
      let color = context.config.command_color_stderr();

      let prefix = color.prefix();
      let suffix = color.suffix();
      let recipe_name = self.name.lexeme();

      eprintln!(
        "{prefix}---> {recipe_name} completed in {:.3}s{suffix}",
        elapsed.as_secs_f64(),
      );
    }

    result
  }

  fn run_shell<'a>(
    &self,
    context: &ExecutionContext<'a>,
    env: &BTreeMap<String, String>,
    mut evaluator: Evaluator<'a>,
    positional: &[String],
    scope: &Scope<'a>,
  ) -> RunResult {
    let config = &context.config;
    let settings = &context.module.settings;

    let mut lines = self.body.iter().peekable();
    let mut line_number = self.line_number() + 1;

    let working_directory = self.working_directory(context, &mut evaluator)?;

    let timestamp_format = self.timestamp_format(config, &mut evaluator)?;

    loop {
      let Some(line) = lines.peek() else {
        return Ok(());
      };

      let mut evaluated = String::new();
      let mut continued = false;

      let comment_line = settings.ignore_comments && line.is_comment();
      let sigils = line.sigils(settings);

      for line in lines.by_ref() {
        line_number = line.number + 1;
        if !comment_line {
          evaluated += &evaluator.evaluate_line(line, continued)?;
        }
        if line.is_continuation() && !comment_line {
          continued = true;
          evaluated.pop();
        } else {
          break;
        }
      }

      if comment_line {
        continue;
      }

      let command = &evaluated[sigils.len()..];

      if command.is_empty() {
        continue;
      }

      let guard = sigils.contains(&Sigil::Guard);
      let infallible = sigils.contains(&Sigil::Infallible);
      let quiet = sigils.contains(&Sigil::Quiet);

      let timestamp = timestamp_format
        .as_deref()
        .map(|format| datetime_format(chrono::Local::now(), format).map_err(Error::DatetimeFormat))
        .transpose()?;

      if settings.skip_recipes(config)
        || config.verbosity.loquacious()
        || timestamp.is_some()
        || !((quiet ^ self.quiet)
          || (settings.quiet && !self.no_quiet())
          || config.verbosity.quiet())
      {
        let color = config.command_color_stderr();

        if let Some(timestamp) = timestamp {
          eprint!("[{}] ", color.paint(&timestamp));
        }

        eprintln!("{}", color.paint(command));
      }

      if settings.skip_recipes(config) {
        continue;
      }

      let mut cmd = settings.shell_command(config);

      if let Some(working_directory) = &working_directory {
        cmd.current_dir(working_directory);
      }

      cmd.shell_arg(command);

      if self.takes_positional_arguments(settings) {
        cmd.arg(self.name.lexeme());
        cmd.args(positional);
      }

      if config.verbosity.quiet() {
        cmd.stderr(Stdio::null());
        cmd.stdout(Stdio::null());
      }

      let environment =
        Environment::new(context.dotenv, scope, settings, &context.module.unexports);

      environment.export(&mut cmd);

      for (key, value) in env {
        cmd.env(key, value);
      }

      let (result, caught) = cmd.status_guard();

      match result {
        Ok(exit_status) => {
          if let Some(code) = exit_status.code() {
            if code != 0 {
              if guard {
                if code == 1 {
                  return Ok(());
                }

                return Err(Error::GuardCode {
                  recipe: self.name().into(),
                  line_number,
                  code,
                });
              } else if !infallible {
                return Err(Error::Code {
                  recipe: self.name().into(),
                  line_number: Some(line_number),
                  code,
                  print_message: self.print_exit_message(settings),
                });
              }
            }
          } else if !infallible {
            return Err(Error::from_signal(
              exit_status,
              Some(line_number),
              self.print_exit_message(settings),
              self.name(),
            ));
          }
        }
        Err(spawn_error) => {
          return Err(Error::ShellIo {
            recipe: self.name().into(),
            shell: settings.shell(config).0.into(),
            spawn_error,
          });
        }
      }

      if let Some(signal) = caught {
        if self.continue_on(signal) || infallible {
          SignalHandler::clear();
        } else {
          return Err(Error::Interrupted { signal });
        }
      }
    }
  }

  fn cache_status(
    &self,
    cache: &Cache,
    context: &ExecutionContext<'_>,
    environment: &Environment,
    evaluated_lines: &[String],
    evaluator: &mut Evaluator<'_>,
    executor: &Executor,
    extension: Option<&str>,
    positional: &[String],
    working_directory: Option<&Utf8Path>,
  ) -> RunResult<Option<CacheStatus>> {
    if context.config.no_cache {
      return Ok(None);
    }

    let Some(Attribute::Cache {
      environment: environment_attribute,
      extra,
      inputs,
      outputs,
    }) = self.attributes.get(AttributeKind::Cache)
    else {
      return Ok(None);
    };

    let working_directory = match working_directory {
      Some(working_directory) => working_directory.to_owned(),
      None => dir::current_directory()?,
    };

    let environment_attribute = environment_attribute
      .as_ref()
      .map(|environment| evaluator.evaluate_value(environment))
      .transpose()?;

    let environment = if let Some(names) = environment_attribute {
      let mut variables = BTreeMap::new();

      for name in names {
        let value = if let Some(value) = environment.variables.get(&name) {
          value.clone()
        } else {
          match env::var(&name) {
            Err(env::VarError::NotPresent) => None,
            Err(env::VarError::NotUnicode(value)) => {
              return Err(Error::EnvVarUnicode { name, value });
            }
            Ok(value) => Some(value),
          }
        };

        variables.insert(name, value);
      }

      variables
    } else {
      environment.variables.clone()
    };

    let extra = extra
      .as_ref()
      .map(|extra| evaluator.evaluate_value(extra))
      .transpose()?;

    let inputs = inputs
      .as_ref()
      .map(|inputs| {
        let inputs = evaluator.evaluate_value(inputs)?;
        Cache::inputs(inputs, &working_directory)
      })
      .transpose()?;

    let outputs = outputs
      .as_ref()
      .map(|outputs| -> RunResult<BTreeMap<String, Utf8PathBuf>> {
        let outputs = evaluator.evaluate_value(outputs)?;
        Ok(
          outputs
            .into_elements()
            .into_iter()
            .map(|output| (output.clone(), working_directory.join(output)))
            .collect(),
        )
      })
      .transpose()?
      .unwrap_or_default();

    let key = CacheKey {
      body: evaluated_lines,
      environment,
      executor,
      extension,
      extra,
      inputs,
      positional: self
        .takes_positional_arguments(&context.module.settings)
        .then_some(positional),
      recipe: self.recipe_path(),
      working_directory: Some(&working_directory),
    };

    Ok(Some(cache.status(context.config, key, outputs)?))
  }

  pub(crate) fn run_script<'a>(
    &self,
    cache: &Cache,
    context: &ExecutionContext<'a>,
    env: &BTreeMap<String, String>,
    mut evaluator: Evaluator<'a>,
    positional: &[String],
    scope: &Scope<'a>,
  ) -> RunResult {
    let config = &context.config;
    let settings = &context.module.settings;

    if let Some(format) = self.timestamp_format(config, &mut evaluator)? {
      let timestamp =
        datetime_format(chrono::Local::now(), &format).map_err(Error::DatetimeFormat)?;

      let color = config.command_color_stderr();

      eprintln!("[{}] {}", color.paint(&timestamp), self.name);
    }

    let mut evaluated_lines = Vec::new();
    for line in &self.body {
      evaluated_lines.push(evaluator.evaluate_line(line, false)?);
    }

    if config.verbosity.loud() && (settings.skip_recipes(config) || self.quiet) {
      let color = config.command_color_stderr();

      for line in &evaluated_lines {
        eprintln!("{}", color.paint(line));
      }
    }

    if settings.skip_recipes(config) {
      return Ok(());
    }

    let executor = if self.attributes.contains(AttributeKind::Script) {
      let Some(Attribute::Script(interpreter)) = self.attributes.get(AttributeKind::Script) else {
        unreachable!();
      };
      Executor::Command(
        interpreter
          .as_ref()
          .map(|interpreter| Interpreter {
            command: interpreter.command.cooked.clone(),
            arguments: interpreter
              .arguments
              .iter()
              .map(|argument| argument.cooked.clone())
              .collect(),
          })
          .or_else(|| context.module.settings.script_interpreter.clone())
          .unwrap_or_else(|| Interpreter::default_script_interpreter().clone()),
      )
    } else if self.body.first().is_some_and(Line::is_shebang) {
      let shebang = &evaluated_lines[0];
      Executor::Shebang(Shebang::new(shebang).ok_or_else(|| Error::InvalidShebang {
        recipe: self.name.clone(),
        shebang: shebang.into(),
      })?)
    } else {
      Executor::Command(
        context
          .module
          .settings
          .script_interpreter
          .clone()
          .unwrap_or_else(|| Interpreter::default_script_interpreter().clone()),
      )
    };

    let working_directory = self.working_directory(context, &mut evaluator)?;

    let mut environment =
      Environment::new(context.dotenv, scope, settings, &context.module.unexports);

    for (name, value) in env {
      environment
        .variables
        .insert(name.clone(), Some(value.clone()));
    }

    let extension = self.attributes.iter().find_map(|attribute| {
      if let Attribute::Extension(extension) = attribute {
        Some(extension.cooked.as_str())
      } else {
        None
      }
    });

    let cache_status = self.cache_status(
      cache,
      context,
      &environment,
      &evaluated_lines,
      &mut evaluator,
      &executor,
      extension,
      positional,
      working_directory.as_deref(),
    )?;

    let cache_lock = match cache_status {
      Some(CacheStatus::Hit) => return Ok(()),
      Some(CacheStatus::Miss(lock)) => Some(lock),
      None => None,
    };

    let tempdir = context.tempdir(self)?;

    let mut path = dir::temporary_directory(&tempdir)?.to_owned();

    path.push(executor.script_filename(self.name(), extension));

    let mut script = executor.script(self, &evaluated_lines);

    if config.verbosity.grandiloquent() {
      eprintln!("{}", config.color.doc().stderr().paint(&script));
    }

    if executor.needs_bom() {
      script.insert(0, '\u{FEFF}');
    }

    fs::write(&path, script).map_err(|error| Error::TempdirIo {
      recipe: self.name().into(),
      io_error: error,
    })?;

    let mut command = executor.command(config, &path, self.name(), working_directory.as_deref())?;

    if self.takes_positional_arguments(settings) {
      command.args(positional);
    }

    environment.export(&mut command);

    // run it!
    let (result, caught) = command.status_guard();

    match result {
      Ok(exit_status) => {
        if let Some(code) = exit_status.code() {
          if code != 0 {
            return Err(Error::Code {
              recipe: self.name().into(),
              line_number: None,
              code,
              print_message: self.print_exit_message(settings),
            });
          }
        } else {
          return Err(Error::from_signal(
            exit_status,
            None,
            self.print_exit_message(settings),
            self.name(),
          ));
        }
      }
      Err(spawn_error) => return Err(executor.error(self.name(), spawn_error)),
    }

    if let Some(signal) = caught {
      if self.continue_on(signal) {
        SignalHandler::clear();
      } else {
        return Err(Error::Interrupted { signal });
      }
    }

    if let Some(cache_lock) = cache_lock {
      cache_lock.save(self.name())?;
    }

    Ok(())
  }

  pub(crate) fn groups(&self) -> BTreeSet<String> {
    self
      .attributes
      .groups()
      .into_iter()
      .map(|group| group.cooked)
      .collect()
  }

  pub(crate) fn doc(&self) -> Option<&str> {
    self.doc.as_deref()
  }

  pub(crate) fn priors(&self) -> &[Dependency] {
    &self.dependencies[..self.priors]
  }

  pub(crate) fn subsequents(&self) -> &[Dependency] {
    &self.dependencies[self.priors..]
  }
}

impl<D: Display> ColorDisplay for Recipe<D> {
  fn fmt(&self, f: &mut Formatter, color: Color) -> fmt::Result {
    if self.quiet {
      write!(f, "@{}", self.name)?;
    } else {
      write!(f, "{}", self.name)?;
    }

    for parameter in &self.parameters {
      write!(f, " {}", parameter.color_display(color))?;
    }
    write!(f, ":")?;

    for (i, dependency) in self.dependencies.iter().enumerate() {
      if i == self.priors {
        write!(f, " &&")?;
      }

      write!(f, " {dependency}")?;
    }

    if let Some(trailing_comment) = &self.trailing_comment {
      write!(f, " {trailing_comment}")?;
    }

    for (i, line) in self.body.iter().enumerate() {
      if i == 0 {
        writeln!(f)?;
      }
      for (j, fragment) in line.fragments.iter().enumerate() {
        if j == 0 {
          write!(f, "{}{}", color.margin(), color.indentation())?;
        }
        match fragment {
          Fragment::Text { token } => write!(f, "{}", token.lexeme())?,
          Fragment::Interpolation { expression, .. } => write!(f, "{{{{ {expression} }}}}")?,
        }
      }
      if i + 1 < self.body.len() {
        writeln!(f)?;
      }
    }
    Ok(())
  }
}

impl<D> Keyed for Recipe<D> {
  fn key(&self) -> &str {
    self.name.lexeme()
  }
}
