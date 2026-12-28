use super::*;

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Alias<'a> {
  attributes: Vec<&'a str>,
  name: &'a str,
  target: &'a str,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Assignment<'a> {
  eager: bool,
  export: bool,
  name: &'a str,
  private: bool,
  value: serde_json::Value,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Dependency<'a> {
  arguments: Vec<Value>,
  recipe: &'a str,
  star: Option<usize>,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Interpreter<'a> {
  arguments: Vec<&'a str>,
  command: &'a str,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Module<'a> {
  aliases: BTreeMap<&'a str, Alias<'a>>,
  assignments: BTreeMap<&'a str, Assignment<'a>>,
  doc: Option<&'a str>,
  first: Option<&'a str>,
  groups: Vec<&'a str>,
  module_path: &'a str,
  modules: BTreeMap<&'a str, Module<'a>>,
  recipes: BTreeMap<&'a str, Recipe<'a>>,
  settings: Settings<'a>,
  source: PathBuf,
  unexports: Vec<&'a str>,
  warnings: Vec<&'a str>,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Parameter<'a> {
  default: Option<&'a str>,
  export: bool,
  flag: bool,
  help: Option<&'a str>,
  kind: &'a str,
  long: Option<&'a str>,
  max: Option<u64>,
  min: Option<u64>,
  multiple: bool,
  name: &'a str,
  pattern: Option<Vec<&'a str>>,
  short: Option<char>,
  value: Option<&'a str>,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Recipe<'a> {
  attributes: Vec<Value>,
  body: Vec<Value>,
  dependencies: Vec<Dependency<'a>>,
  doc: Option<&'a str>,
  name: &'a str,
  namepath: &'a str,
  parameters: Vec<Parameter<'a>>,
  priors: u32,
  private: bool,
  quiet: bool,
  shebang: bool,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
enum Dotenv<'a> {
  Many(Vec<&'a str>),
  One(&'a str),
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum DryRun {
  #[default]
  All,
  Recipes,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Settings<'a> {
  allow_duplicate_recipes: bool,
  allow_duplicate_variables: bool,
  default_list: bool,
  default_script: bool,
  dotenv_command: Vec<String>,
  dotenv_filename: Option<Dotenv<'a>>,
  dotenv_load: bool,
  dotenv_override: bool,
  dotenv_path: Option<Dotenv<'a>>,
  dotenv_required: bool,
  dry_run: DryRun,
  export: bool,
  fallback: bool,
  guards: bool,
  ignore_comments: bool,
  indentation: Option<&'a str>,
  lazy: bool,
  lists: bool,
  no_cd: bool,
  no_exit_message: bool,
  positional_arguments: bool,
  quiet: bool,
  script_interpreter: Option<Interpreter<'a>>,
  shell: Option<Interpreter<'a>>,
  tempdir: Option<&'a str>,
  unstable: bool,
  windows_powershell: bool,
  windows_shell: Option<&'a str>,
  working_directory: Option<&'a str>,
}

#[track_caller]
fn case(justfile: &str, expected: Module) {
  case_with_submodule(justfile, None, expected);
}

fn fix_source(dir: &Path, module: &mut Module) {
  let filename = if module.source.as_os_str().is_empty() {
    Path::new("justfile")
  } else {
    &module.source
  };

  module.source = if cfg!(target_os = "macos") {
    dir.canonicalize().unwrap().join(filename)
  } else {
    dir.join(filename)
  };

  for module in module.modules.values_mut() {
    fix_source(dir, module);
  }
}

#[track_caller]
fn case_with_submodule(justfile: &str, submodule: Option<(&str, &str)>, mut expected: Module) {
  let mut test = Test::new()
    .justfile(justfile)
    .args(["--dump", "--dump-format", "json"])
    .stdout_regex(".*");

  if let Some((path, source)) = submodule {
    test = test.write(path, source);
  }

  fix_source(test.tempdir.path(), &mut expected);

  let actual = test.success().stdout;

  let actual: Module = serde_json::from_str(actual.as_str()).unwrap();
  pretty_assertions::assert_eq!(actual, expected);
}

#[test]
fn alias() {
  case(
    "
      alias f := foo

      foo:
    ",
    Module {
      aliases: [(
        "f",
        Alias {
          name: "f",
          target: "foo",
          ..default()
        },
      )]
      .into(),
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn assignment() {
  case(
    "foo := 'bar'",
    Module {
      assignments: [(
        "foo",
        Assignment {
          name: "foo",
          value: "bar".into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn private_assignment() {
  case(
    "
      _foo := 'foo'
      [private]
      bar := 'bar'
    ",
    Module {
      assignments: [
        (
          "_foo",
          Assignment {
            name: "_foo",
            value: "foo".into(),
            private: true,
            ..default()
          },
        ),
        (
          "bar",
          Assignment {
            name: "bar",
            value: "bar".into(),
            private: true,
            ..default()
          },
        ),
      ]
      .into(),
      ..default()
    },
  );
}

#[test]
fn body() {
  case(
    "
      foo:
        bar
        abc{{ 'xyz' }}def
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          body: [json!(["bar"]), json!(["abc", ["xyz"], "def"])].into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn dependencies() {
  case(
    "
      foo:
      bar: foo
    ",
    Module {
      first: Some("foo"),
      recipes: [
        (
          "foo",
          Recipe {
            name: "foo",
            namepath: "foo",
            ..default()
          },
        ),
        (
          "bar",
          Recipe {
            name: "bar",
            namepath: "bar",
            dependencies: [Dependency {
              recipe: "foo",
              ..default()
            }]
            .into(),
            priors: 1,
            ..default()
          },
        ),
      ]
      .into(),
      ..default()
    },
  );
}

#[test]
fn dependency_argument() {
  case(
    "
      x := 'foo'
      foo *args:
      bar: (
        foo
        'baz'
        ('baz')
        ('a' + 'b')
        `echo`
        x
        if 'a' == 'b' { 'c' } else { 'd' }
        arch()
        env_var('foo')
        join('a', 'b')
        replace('a', 'b', 'c')
      )
    ",
    Module {
      assignments: [(
        "x",
        Assignment {
          name: "x",
          value: "foo".into(),
          ..default()
        },
      )]
      .into(),
      first: Some("foo"),
      recipes: [
        (
          "foo",
          Recipe {
            name: "foo",
            namepath: "foo",
            parameters: [Parameter {
              kind: "star",
              name: "args",
              ..default()
            }]
            .into(),
            ..default()
          },
        ),
        (
          "bar",
          Recipe {
            name: "bar",
            namepath: "bar",
            dependencies: [Dependency {
              recipe: "foo",
              arguments: [
                json!("baz"),
                json!("baz"),
                json!(["concatenate", "a", "b"]),
                json!(["evaluate", "echo"]),
                json!(["variable", "x"]),
                json!(["if", ["==", "a", "b"], "c", "d"]),
                json!(["call", "arch"]),
                json!(["call", "env_var", "foo"]),
                json!(["call", "join", "a", "b"]),
                json!(["call", "replace", "a", "b", "c"]),
              ]
              .into(),
              star: None,
            }]
            .into(),
            priors: 1,
            ..default()
          },
        ),
      ]
      .into(),
      ..default()
    },
  );
}

#[test]
fn duplicate_recipes() {
  case(
    "
      set allow-duplicate-recipes
      alias f := foo

      foo:
      foo bar:
    ",
    Module {
      aliases: [(
        "f",
        Alias {
          name: "f",
          target: "foo",
          ..default()
        },
      )]
      .into(),
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          parameters: [Parameter {
            kind: "singular",
            name: "bar",
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      settings: Settings {
        allow_duplicate_recipes: true,
        ..default()
      },
      ..default()
    },
  );
}

#[test]
fn duplicate_variables() {
  case(
    "
      set allow-duplicate-variables
      x := 'foo'
      x := 'bar'
    ",
    Module {
      assignments: [(
        "x",
        Assignment {
          name: "x",
          value: "bar".into(),
          ..default()
        },
      )]
      .into(),
      settings: Settings {
        allow_duplicate_variables: true,
        ..default()
      },
      ..default()
    },
  );
}

#[test]
fn doc_comment() {
  case(
    "# hello\nfoo:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          doc: Some("hello"),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn empty_justfile() {
  case("", Module::default());
}

#[test]
fn parameters() {
  case(
    "
      a:
      b x:
      c x='y':
      d +x:
      e *x:
      f $x:
    ",
    Module {
      first: Some("a"),
      recipes: [
        (
          "a",
          Recipe {
            name: "a",
            namepath: "a",
            ..default()
          },
        ),
        (
          "b",
          Recipe {
            name: "b",
            namepath: "b",
            parameters: [Parameter {
              kind: "singular",
              name: "x",
              ..default()
            }]
            .into(),
            ..default()
          },
        ),
        (
          "c",
          Recipe {
            name: "c",
            namepath: "c",
            parameters: [Parameter {
              default: Some("y"),
              kind: "singular",
              name: "x",
              ..default()
            }]
            .into(),
            ..default()
          },
        ),
        (
          "d",
          Recipe {
            name: "d",
            namepath: "d",
            parameters: [Parameter {
              kind: "plus",
              name: "x",
              ..default()
            }]
            .into(),
            ..default()
          },
        ),
        (
          "e",
          Recipe {
            name: "e",
            namepath: "e",
            parameters: [Parameter {
              kind: "star",
              name: "x",
              ..default()
            }]
            .into(),
            ..default()
          },
        ),
        (
          "f",
          Recipe {
            name: "f",
            namepath: "f",
            parameters: [Parameter {
              export: true,
              kind: "singular",
              name: "x",
              ..default()
            }]
            .into(),
            ..default()
          },
        ),
      ]
      .into(),
      ..default()
    },
  );
}

#[test]
fn priors() {
  case(
    "
      a:
      b: a && c
      c:
    ",
    Module {
      first: Some("a"),
      recipes: [
        (
          "a",
          Recipe {
            name: "a",
            namepath: "a",
            ..default()
          },
        ),
        (
          "b",
          Recipe {
            dependencies: [
              Dependency {
                recipe: "a",
                ..default()
              },
              Dependency {
                recipe: "c",
                ..default()
              },
            ]
            .into(),
            name: "b",
            namepath: "b",
            priors: 1,
            ..default()
          },
        ),
        (
          "c",
          Recipe {
            name: "c",
            namepath: "c",
            ..default()
          },
        ),
      ]
      .into(),
      ..default()
    },
  );
}

#[test]
fn private() {
  case(
    "_foo:",
    Module {
      first: Some("_foo"),
      recipes: [(
        "_foo",
        Recipe {
          name: "_foo",
          namepath: "_foo",
          private: true,
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn quiet() {
  case(
    "@foo:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          quiet: true,
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn settings() {
  case(
    "
      set allow-duplicate-recipes
      set default-list
      set default-script
      set dotenv-filename := \"filename\"
      set dotenv-load
      set dotenv-path := \"path\"
      set dry-run := \"recipes\"
      set export
      set fallback
      set ignore-comments
      set indentation := \"  \"
      set positional-arguments
      set quiet
      set script-interpreter := ['d', 'e', 'f']
      set shell := ['a', 'b', 'c']
      foo:
        #!bar
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          shebang: true,
          body: [json!(["#!bar"])].into(),
          ..default()
        },
      )]
      .into(),
      settings: Settings {
        allow_duplicate_recipes: true,
        default_list: true,
        default_script: true,
        dotenv_filename: Some(Dotenv::One("filename")),
        dotenv_path: Some(Dotenv::One("path")),
        dotenv_load: true,
        dry_run: DryRun::Recipes,
        export: true,
        fallback: true,
        ignore_comments: true,
        indentation: Some("  "),
        positional_arguments: true,
        quiet: true,
        script_interpreter: Some(Interpreter {
          arguments: ["e", "f"].into(),
          command: "d",
        }),
        shell: Some(Interpreter {
          arguments: ["b", "c"].into(),
          command: "a",
        }),
        ..default()
      },
      ..default()
    },
  );
}

#[test]
fn dotenv_filename_list() {
  let test = Test::new()
    .justfile(
      "
        set lists
        set dotenv-filename := ['foo', 'bar']

        foo:
      ",
    )
    .unstable()
    .args(["--dump", "--dump-format", "json"])
    .stdout_regex(".*");

  let mut expected = Module {
    first: Some("foo"),
    recipes: [(
      "foo",
      Recipe {
        name: "foo",
        namepath: "foo",
        ..default()
      },
    )]
    .into(),
    settings: Settings {
      dotenv_filename: Some(Dotenv::Many(vec!["foo", "bar"])),
      lists: true,
      ..default()
    },
    ..default()
  };

  fix_source(test.tempdir.path(), &mut expected);

  let stdout = test.success().stdout;
  let actual = serde_json::from_str::<Module>(&stdout).unwrap();

  pretty_assertions::assert_eq!(actual, expected);
}

#[test]
fn dotenv_command() {
  let test = Test::new()
    .justfile(
      "
        set dotenv-command := 'echo FOO=bar'

        foo:
      ",
    )
    .args(["--dump", "--dump-format", "json"])
    .stdout_regex(".*");

  let mut expected = Module {
    first: Some("foo"),
    recipes: [(
      "foo",
      Recipe {
        name: "foo",
        namepath: "foo",
        ..default()
      },
    )]
    .into(),
    settings: Settings {
      dotenv_command: vec!["echo FOO=bar".into()],
      ..default()
    },
    ..default()
  };

  fix_source(test.tempdir.path(), &mut expected);

  let stdout = test.success().stdout;
  let actual = serde_json::from_str::<Module>(&stdout).unwrap();

  pretty_assertions::assert_eq!(actual, expected);
}

#[test]
fn list_concatenation() {
  let test = Test::new()
    .justfile(
      "
        set lists

        foo := ['bar'] ++ ['baz']
      ",
    )
    .unstable()
    .args(["--dump", "--dump-format", "json"])
    .stdout_regex(".*");

  let mut expected = Module {
    assignments: [(
      "foo",
      Assignment {
        name: "foo",
        value: json!(["list-concatenate", ["list", "bar"], ["list", "baz"]]),
        ..default()
      },
    )]
    .into(),
    settings: Settings {
      lists: true,
      ..default()
    },
    ..default()
  };

  fix_source(test.tempdir.path(), &mut expected);

  let stdout = test.success().stdout;
  let actual = serde_json::from_str::<Module>(&stdout).unwrap();

  pretty_assertions::assert_eq!(actual, expected);
}

#[test]
fn shebang() {
  case(
    "
      foo:
        #!bar
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          shebang: true,
          body: [json!(["#!bar"])].into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn simple() {
  case(
    "foo:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn attribute() {
  case(
    "
      [no-exit-message]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [json!("no-exit-message")].into(),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn continue_attribute_default() {
  case(
    "
      [continue]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [json!({"continue": []})].into(),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn continue_attribute_signals() {
  case(
    "
      [continue('SIGINT', 'SIGHUP')]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [json!({"continue": ["SIGHUP", "SIGINT"]})].into(),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn single_metadata_attribute() {
  case(
    "
      [metadata('example')]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [json!({"metadata": ["example"]})].into(),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn multiple_metadata_attributes() {
  case(
    "
      [metadata('example')]
      [metadata('sample')]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [
            json!({"metadata": ["example"]}),
            json!({"metadata": ["sample"]}),
          ]
          .into(),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn multiple_metadata_attributes_with_multiple_arguments() {
  case(
    "
      [metadata('example', 'arg1')]
      [metadata('sample', 'argument')]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [
            json!({"metadata": ["example", "arg1"]}),
            json!({"metadata": ["sample", "argument"]}),
          ]
          .into(),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn module() {
  case_with_submodule(
    "
      # hello
      mod foo
    ",
    Some(("foo.just", "bar:")),
    Module {
      modules: [(
        "foo",
        Module {
          doc: Some("hello"),
          first: Some("bar"),
          module_path: "foo",
          source: "foo.just".into(),
          recipes: [(
            "bar",
            Recipe {
              name: "bar",
              namepath: "foo::bar",
              ..default()
            },
          )]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn module_doc_attribute_empty_string() {
  case_with_submodule(
    "
      [doc('')]
      mod foo
    ",
    Some(("foo.just", "bar:")),
    Module {
      modules: [(
        "foo",
        Module {
          doc: Some(""),
          first: Some("bar"),
          module_path: "foo",
          source: "foo.just".into(),
          recipes: [(
            "bar",
            Recipe {
              name: "bar",
              namepath: "foo::bar",
              ..default()
            },
          )]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn module_group() {
  case_with_submodule(
    "
      [group('alpha')]
      mod foo
    ",
    Some(("foo.just", "bar:")),
    Module {
      modules: [(
        "foo",
        Module {
          first: Some("bar"),
          groups: ["alpha"].into(),
          module_path: "foo",
          source: "foo.just".into(),
          recipes: [(
            "bar",
            Recipe {
              name: "bar",
              namepath: "foo::bar",
              ..default()
            },
          )]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn module_aliases() {
  case_with_submodule(
    "
      mod foo

      alias b := foo::bar
    ",
    Some(("foo.just", "alias c := bar\n\nbar:")),
    Module {
      aliases: [(
        "b",
        Alias {
          name: "b",
          target: "foo::bar",
          ..default()
        },
      )]
      .into(),
      modules: [(
        "foo",
        Module {
          aliases: [(
            "c",
            Alias {
              name: "c",
              target: "bar",
              ..default()
            },
          )]
          .into(),
          first: Some("bar"),
          module_path: "foo",
          source: "foo.just".into(),
          recipes: [(
            "bar",
            Recipe {
              name: "bar",
              namepath: "foo::bar",
              ..default()
            },
          )]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn module_dependencies() {
  case_with_submodule(
    "
      mod foo

      bar:
      baz: foo::bar
    ",
    Some(("foo.just", "bar:")),
    Module {
      first: Some("bar"),
      modules: [(
        "foo",
        Module {
          first: Some("bar"),
          module_path: "foo",
          source: "foo.just".into(),
          recipes: [(
            "bar",
            Recipe {
              name: "bar",
              namepath: "foo::bar",
              ..default()
            },
          )]
          .into(),
          ..default()
        },
      )]
      .into(),
      recipes: [
        (
          "bar",
          Recipe {
            name: "bar",
            namepath: "bar",
            ..default()
          },
        ),
        (
          "baz",
          Recipe {
            name: "baz",
            namepath: "baz",
            dependencies: [Dependency {
              recipe: "foo::bar",
              ..default()
            }]
            .into(),
            priors: 1,
            ..default()
          },
        ),
      ]
      .into(),
      ..default()
    },
  );
}

#[test]
fn recipes_with_private_attribute_are_private() {
  case(
    "
      [private]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [json!("private")].into(),
          name: "foo",
          namepath: "foo",
          private: true,
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn doc_attribute_overrides_comment() {
  case(
    "
      # COMMENT
      [doc('ATTRIBUTE')]
      foo:
    ",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          attributes: [json!({"doc": "ATTRIBUTE"})].into(),
          doc: Some("ATTRIBUTE"),
          name: "foo",
          namepath: "foo",
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn format_string() {
  case(
    "
      foo := f'abc'
    ",
    Module {
      assignments: [(
        "foo",
        Assignment {
          name: "foo",
          value: json!(["format", "abc"]),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
  case(
    "
      foo := f'abc{{'bar'}}xyz'
    ",
    Module {
      assignments: [(
        "foo",
        Assignment {
          name: "foo",
          value: json!(["format", "abc", "bar", "xyz"]),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
  case(
    "
      foo := f'abc{{'bar'}}xyz{{'baz' + 'buzz'}}123'
    ",
    Module {
      assignments: [(
        "foo",
        Assignment {
          name: "foo",
          value: json!([
            "format",
            "abc",
            "bar",
            "xyz",
            ["concatenate", "baz", "buzz"],
            "123"
          ]),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn arg_pattern() {
  case(
    "[arg('bar', pattern='BAR')]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": null,
              "long": null,
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": ["BAR"],
              "short": null,
              "value": null,
            }
          })]
          .into(),
          parameters: [Parameter {
            kind: "singular",
            name: "bar",
            pattern: Some(vec!["BAR"]),
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn arg_long() {
  case(
    "[arg('bar', long='BAR')]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": null,
              "long": "BAR",
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": null,
              "short": null,
              "value": null,
            }
          })]
          .into(),
          parameters: [Parameter {
            kind: "singular",
            name: "bar",
            long: Some("BAR"),
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn arg_short() {
  case(
    "[arg('bar', short='B')]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": null,
              "long": null,
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": null,
              "short": "B",
              "value": null,
            }
          })]
          .into(),
          parameters: [Parameter {
            kind: "singular",
            name: "bar",
            short: Some('B'),
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn arg_value() {
  case(
    "[arg('bar', short='B', value='hello')]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": null,
              "long": null,
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": null,
              "short": "B",
              "value": "hello",
            }
          })]
          .into(),
          parameters: [Parameter {
            kind: "singular",
            name: "bar",
            short: Some('B'),
            value: Some("hello"),
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn arg_flag() {
  case(
    "set unstable\nset lists\n[arg('bar', long, flag)]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": null,
              "long": "bar",
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": null,
              "short": null,
              "value": null,
            }
          })]
          .into(),
          parameters: [Parameter {
            flag: true,
            kind: "singular",
            long: Some("bar"),
            name: "bar",
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      settings: Settings {
        lists: true,
        unstable: true,
        ..default()
      },
      ..default()
    },
  );
}

#[test]
fn arg_multiple() {
  case(
    "set unstable\nset lists\n[arg('bar', long, multiple)]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": null,
              "long": "bar",
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": null,
              "short": null,
              "value": null,
            }
          })]
          .into(),
          parameters: [Parameter {
            kind: "singular",
            long: Some("bar"),
            multiple: true,
            name: "bar",
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      settings: Settings {
        lists: true,
        unstable: true,
        ..default()
      },
      ..default()
    },
  );
}

#[test]
fn arg_help() {
  case(
    "[arg('bar', help='hello')]\nfoo bar:",
    Module {
      first: Some("foo"),
      recipes: [(
        "foo",
        Recipe {
          name: "foo",
          namepath: "foo",
          attributes: [json!({
            "arg": {
              "help": "hello",
              "long": null,
              "max": null,
              "min": null,
              "name": "bar",
              "pattern": null,
              "short": null,
              "value": null,
            }
          })]
          .into(),
          parameters: [Parameter {
            help: Some("hello"),
            kind: "singular",
            name: "bar",
            ..default()
          }]
          .into(),
          ..default()
        },
      )]
      .into(),
      ..default()
    },
  );
}

#[test]
fn json_dump_unexports_order_is_nondeterministic() {
  Test::new()
    .justfile(
      "
        unexport a
        unexport b
        unexport c
        unexport d
        unexport e
        unexport f
        unexport g
        unexport h
        unexport i
        unexport j
      ",
    )
    .args(["--dump", "--dump-format", "json"])
    .stdout_regex(r#".*"unexports":\["a","b","c","d","e","f","g","h","i","j"\].*"#)
    .success();
}
