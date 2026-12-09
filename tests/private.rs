use super::*;

#[test]
fn private_attribute_for_recipe() {
  Test::new()
    .justfile(
      "
        [private]
        foo:
      ",
    )
    .args(["--list"])
    .stdout(
      "
        Available recipes:
      ",
    )
    .success();
}

#[test]
fn private_attribute_for_alias() {
  Test::new()
    .justfile(
      "
        [private]
        alias f := foo

        foo:
      ",
    )
    .args(["--list"])
    .stdout(
      "
        Available recipes:
            foo
      ",
    )
    .success();
}

#[test]
fn private_attribute_for_module() {
  Test::new()
    .write("foo.just", "bar:")
    .justfile(
      "
        [private]
        mod foo

        baz:
      ",
    )
    .arg("--list")
    .stdout(
      "
        Available recipes:
            baz
      ",
    )
    .success();
}

#[test]
fn private_variables_are_not_listed() {
  Test::new()
    .justfile(
      "
        [private]
        foo := 'one'
        bar := 'two'
        _baz := 'three'
      ",
    )
    .args(["--variables"])
    .stdout("bar\n")
    .success();
}

#[test]
fn include_private() {
  Test::new()
    .write("qux.just", "quux:")
    .justfile(
      "
        # foo doc
        foo:

        # bar doc
        _bar:

        # baz doc
        [private]
        baz:

        [private]
        alias f := foo

        alias _g := foo

        alias b := _bar

        # qux doc
        [private]
        mod qux
      ",
    )
    .args(["--list", "--include-private"])
    .stdout(
      "
        Available recipes:
            _bar    # bar doc [alias: b]
            baz     # baz doc
            foo     # foo doc [aliases: _g, f]
            qux ... # qux doc
      ",
    )
    .success();
}

#[test]
fn include_private_environment_variable() {
  Test::new()
    .justfile(
      "
        foo:

        _bar:
      ",
    )
    .env("JUST_INCLUDE_PRIVATE", "true")
    .arg("--list")
    .stdout(
      "
        Available recipes:
            _bar
            foo
      ",
    )
    .success();
}
