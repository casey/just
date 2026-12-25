use super::*;

fn complete_args<'a>(words: &[&'a str]) -> Vec<&'a str> {
  ["--", "just"]
    .into_iter()
    .chain(words.iter().copied())
    .collect()
}

#[test]
fn completion_scripts() {
  for shell in ["bash", "elvish", "fish", "nushell", "powershell", "zsh"] {
    Test::new()
      .justfile("")
      .args(["--completions", shell])
      .stdout_regex(if shell == "nushell" {
        ".*"
      } else {
        ".*JUST_COMPLETE.*"
      })
      .success();
  }
}

#[test]
fn recipes() {
  Test::new()
    .justfile(
      "
        foo:
        bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[""]))
    .stdout_regex("bar\nfoo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn recipe_prefix_filter() {
  Test::new()
    .justfile(
      "
        foo:
        bar:
        baz:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["b"]))
    .stdout("bar\nbaz\n")
    .success();
}

#[test]
fn private_recipes_excluded() {
  Test::new()
    .justfile(
      "
        foo:
        _bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[""]))
    .stdout_regex("foo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn include_private() {
  Test::new()
    .justfile(
      "
        [private]
        mod foo

        bar:

        _baz:
      ",
    )
    .write("foo.just", "qux:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--include-private", "--list", ""]))
    .stdout_regex("foo\n_baz\nbar\nfoo::qux\n.\nfoo.just\njustfile\n--.*")
    .success();
}

#[test]
fn doc_comments() {
  Test::new()
    .justfile(
      "
        # doc
        foo:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[""]))
    .stdout_regex("foo\tdoc\n.\njustfile\n--.*")
    .success();
}

#[test]
fn show_recipes() {
  Test::new()
    .justfile(
      "
        foo:
        bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--show", ""]))
    .stdout("bar\nfoo\n")
    .success();
}

#[test]
fn variable_completion() {
  Test::new()
    .justfile(
      "
        x := 'a'
        y := 'b'
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--set", ""]))
    .stdout("x\ny\n")
    .success();
}

#[test]
fn variable_completion_filters_by_prefix() {
  Test::new()
    .justfile(
      "
        foo := 'a'
        bar := 'b'
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--set", "f"]))
    .stdout("foo\n")
    .success();
}

#[test]
fn private_variables_excluded() {
  Test::new()
    .justfile(
      "
        x := 'a'
        _y := 'b'
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--set", ""]))
    .stdout("x\n")
    .success();
}

#[test]
fn argument_completion_includes_recipes_and_variables() {
  Test::new()
    .justfile(
      "
        foo:
        x := 'a'
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[""]))
    .stdout_regex("foo\nx=\n.\njustfile\n--.*")
    .success();
}

#[test]
fn module_recipes() {
  Test::new()
    .justfile(
      "
        mod bar
      ",
    )
    .write("bar.just", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[""]))
    .stdout_regex("bar::baz\n.\nbar.just\njustfile\n--.*")
    .success();
}

#[test]
fn justfile_flag_in_completion_words() {
  Test::new()
    .write("foo.just", "bar:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(["--", "just", "--justfile", "foo.just", ""])
    .stdout_regex("bar\n.\nfoo.just\n--.*")
    .success();
}

#[test]
fn bash() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "bash")
    .env("_CLAP_COMPLETE_INDEX", "1")
    .args(complete_args(&[""]))
    .stdout_regex("foo\n.*")
    .success();
}

#[test]
fn elvish() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "elvish")
    .env("_CLAP_COMPLETE_INDEX", "1")
    .args(complete_args(&[""]))
    .stdout_regex("foo\n.*")
    .success();
}

#[test]
fn powershell() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "powershell")
    .args(complete_args(&[""]))
    .stdout_regex("foo\n.*")
    .success();
}

#[test]
fn zsh() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "zsh")
    .env("_CLAP_COMPLETE_INDEX", "1")
    .args(complete_args(&[""]))
    .stdout_regex("foo\n.*")
    .success();
}

#[test]
fn set_malformed_override_path() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--set", ":::", "foo", ""]))
    .stdout_regex("foo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn positional_malformed_override() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[":::=foo", ""]))
    .stdout_regex("foo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn working_directory_without_justfile() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--working-directory", ".", ""]))
    .stdout_regex("foo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn show_malformed_path() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--show", ":::", ""]))
    .stdout_regex("foo\nfoo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn group_completion() {
  Test::new()
    .justfile(
      "
        [group: 'baz']
        foo:

        [group: 'bob']
        bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--group", ""]))
    .stdout("baz\nbob\n")
    .success();
}

#[test]
fn group_completion_filters_by_prefix() {
  Test::new()
    .justfile(
      "
        [group: 'baz']
        foo:

        [group: 'bob']
        bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--group", "ba"]))
    .stdout("baz\n")
    .success();
}

#[test]
fn aliases_not_completed_by_default() {
  Test::new()
    .justfile(
      "
        foo:
        alias b := foo
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&[""]))
    .stdout_regex("foo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn aliases_completed_with_flag() {
  Test::new()
    .justfile(
      "
        foo:
        alias b := foo
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--complete-aliases", ""]))
    .stdout_regex("foo\nb\n.\njustfile\n--.*")
    .success();
}

#[test]
fn aliases_completed_with_environment_variable() {
  Test::new()
    .justfile(
      "
        foo:
        alias b := foo
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .env("JUST_COMPLETE_ALIASES", "true")
    .args(complete_args(&[""]))
    .stdout_regex("foo\nb\n.\njustfile\n--.*")
    .success();
}

#[test]
fn private_aliases_excluded() {
  Test::new()
    .justfile(
      "
        foo:
        alias b := foo
        alias _c := foo
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--complete-aliases", ""]))
    .stdout_regex("foo\nb\n.\njustfile\n--.*")
    .success();
}

#[test]
fn aliases_in_modules() {
  Test::new()
    .justfile(
      "
        mod bar
      ",
    )
    .write(
      "bar.just",
      "
        foo:
        alias b := foo
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--complete-aliases", ""]))
    .stdout_regex("bar::foo\nbar::b\n.\nbar.just\njustfile\n--.*")
    .success();
}

#[test]
fn usage_recipes() {
  Test::new()
    .justfile(
      "
        foo:
        bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--usage", ""]))
    .stdout_regex("bar\nfoo\nbar\nfoo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn rejects_unexpected_arguments() {
  Test::new()
    .justfile("")
    .args(["--completions", "bash", "extra"])
    .stderr(
      "
        error: the argument '--completions <SHELL>' cannot be used with '[ARGUMENTS]...'

        Usage: just --shell <SHELL> --completions <SHELL> [ARGUMENTS]...

        For more information, try '--help'.
      ",
    )
    .status(2);
}

#[test]
fn recipes_with_invalid_config() {
  Test::new()
    .justfile(
      "
        foo:
        bar:
      ",
    )
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .env("JUST_ALIAS_STYLE", "foo")
    .args(complete_args(&[""]))
    .stdout_regex("bar\nfoo\n.\njustfile\n--.*")
    .success();
}

#[test]
fn list_modules() {
  Test::new()
    .justfile(
      "
        # doc
        mod foo
      ",
    )
    .write("foo.just", "mod bar")
    .write("bar.just", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--list", ""]))
    .stdout_regex("foo\tdoc\nfoo::bar\nfoo::bar::baz\n.\nbar.just\nfoo.just\njustfile\n--.*")
    .success();
}

#[test]
fn list_module_aliases_not_completed_by_default() {
  Test::new()
    .justfile(
      "
        mod foo
        alias f := foo
      ",
    )
    .write("foo.just", "")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--list", ""]))
    .stdout_regex("foo\n.\nfoo.just\njustfile\n--.*")
    .success();
}

#[test]
fn list_module_aliases_completed_with_flag() {
  Test::new()
    .justfile(
      "
        # doc
        mod foo
        alias f := foo
      ",
    )
    .write("foo.just", "")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--complete-aliases", "--list", ""]))
    .stdout_regex("foo\tdoc\nf\tdoc\n.\nfoo.just\njustfile\n--.*")
    .success();
}

#[test]
fn clean_recipes_and_modules() {
  Test::new()
    .justfile(
      "
        mod foo
        bar:
      ",
    )
    .write(
      "foo.just",
      "
        mod baz
        qux:
      ",
    )
    .write("baz.just", "quux:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--clean", ""]))
    .stdout_regex(
      "bar\nfoo\nfoo::qux\nfoo::baz\nfoo::baz::quux\n\
       bar\nfoo::qux\nfoo::baz::quux\n.\nbaz.just\nfoo.just\njustfile\n--.*",
    )
    .success();
}

#[test]
fn clean_aliases() {
  Test::new()
    .justfile(
      "
        mod foo
        bar:
        alias b := bar
        alias f := foo
      ",
    )
    .write("foo.just", "")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--complete-aliases", "--clean", ""]))
    .stdout_regex("bar\nb\nf\nfoo\nbar\nb\n.\nfoo.just\njustfile\n--.*")
    .success();
}

#[test]
fn fmt_files() {
  Test::new()
    .justfile("")
    .write("foo", "")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--fmt-files", ""]))
    .stdout("foo\njustfile\n")
    .success();
}

#[test]
fn search_directory_recipes() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["bar/b"]))
    .stdout("bar/baz\n")
    .success();
}

#[test]
fn search_directory_recipes_before_other_arguments() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "bash")
    .env("_CLAP_COMPLETE_INDEX", "1")
    .args(complete_args(&["bar/b", "foo"]))
    .stdout("bar/baz")
    .success();
}

#[test]
fn paths_in_recipe_arguments_are_not_search_directories() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["foo", "bar/"]))
    .stdout("bar/justfile\n")
    .success();
}

#[test]
fn search_directory_as_separate_argument() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["bar/", "baz"]))
    .stdout("baz\n")
    .success();
}

#[test]
fn search_directory_aliases() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "alias b := foo\nfoo:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["--complete-aliases", "bar/b"]))
    .stdout("bar/b\n")
    .success();
}

#[test]
fn search_directory_without_trailing_slash() {
  Test::new()
    .justfile("foo:")
    .shell(false)
    .env("JUST_COMPLETE", "fish")
    .args(complete_args(&["."]))
    .stdout_regex(r"\.[/\\]justfile\n")
    .success();
}

#[test]
fn argument_after_current_word_is_not_search_directory() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "fob:")
    .shell(false)
    .env("JUST_COMPLETE", "bash")
    .env("_CLAP_COMPLETE_INDEX", "1")
    .args(complete_args(&["fo", "bar/"]))
    .stdout("foo")
    .success();
}

#[test]
fn search_directory_recipes_before_path_argument() {
  Test::new()
    .justfile("foo:")
    .write("bar/justfile", "baz:")
    .shell(false)
    .env("JUST_COMPLETE", "bash")
    .env("_CLAP_COMPLETE_INDEX", "1")
    .args(complete_args(&["bar/b", "qux/"]))
    .stdout("bar/baz")
    .success();
}
