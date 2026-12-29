use super::*;

#[test]
fn unexport_environment_variable_shell() {
  Test::new()
    .justfile(
      "
        unexport JUST_TEST_VARIABLE

        @recipe:
            echo ${JUST_TEST_VARIABLE:-default}
      ",
    )
    .env("JUST_TEST_VARIABLE", "foo")
    .stdout("default\n")
    .success();
}

#[test]
fn unexport_environment_variable_shebang() {
  Test::new()
    .justfile(
      "
        unexport JUST_TEST_VARIABLE

        recipe:
            #!/usr/bin/env bash
            echo ${JUST_TEST_VARIABLE:-default}
      ",
    )
    .env("JUST_TEST_VARIABLE", "foo")
    .stdout("default\n")
    .success();
}

#[test]
fn duplicate_unexport_fails() {
  Test::new()
    .justfile(
      "
        unexport JUST_TEST_VARIABLE

        recipe:
            echo \"variable: $JUST_TEST_VARIABLE\"

        unexport JUST_TEST_VARIABLE
      ",
    )
    .env("JUST_TEST_VARIABLE", "foo")
    .stderr(
      "
        error: variable `JUST_TEST_VARIABLE` is unexported multiple times
         ——▶ justfile:6:10
          │
        6 │ unexport JUST_TEST_VARIABLE
          │          ^^^^^^^^^^^^^^^^^^
      ",
    )
    .failure();
}

#[test]
fn export_unexport_conflict() {
  Test::new()
    .justfile(
      "
        unexport JUST_TEST_VARIABLE

        recipe:
            echo variable: $JUST_TEST_VARIABLE

        export JUST_TEST_VARIABLE := 'foo'
      ",
    )
    .stderr(
      "
        error: variable JUST_TEST_VARIABLE is both exported and unexported
         ——▶ justfile:6:8
          │
        6 │ export JUST_TEST_VARIABLE := 'foo'
          │        ^^^^^^^^^^^^^^^^^^
      ",
    )
    .failure();
}

#[test]
fn unexport_doesnt_override_local_recipe_export() {
  Test::new()
    .justfile(
      "
        unexport JUST_TEST_VARIABLE

        recipe $JUST_TEST_VARIABLE:
            @echo \"variable: $JUST_TEST_VARIABLE\"
      ",
    )
    .args(["recipe", "value"])
    .stdout("variable: value\n")
    .success();
}

#[test]
fn unexport_does_not_conflict_with_recipe_syntax() {
  Test::new()
    .justfile(
      "
        unexport foo:
          @echo {{foo}}
      ",
    )
    .args(["unexport", "bar"])
    .stdout("bar\n")
    .success();
}

#[test]
fn unexport_does_not_conflict_with_assignment_syntax() {
  Test::new()
    .justfile("unexport := 'foo'")
    .args(["--evaluate", "unexport"])
    .stdout("foo")
    .success();
}

#[test]
fn unexport_applies_to_parent_exports_in_assignments() {
  Test::new()
    .justfile(
      "
        export JUST_TEST_VARIABLE := 'foo'

        mod bar
      ",
    )
    .write(
      "bar.just",
      "
        unexport JUST_TEST_VARIABLE

        x := `echo ${JUST_TEST_VARIABLE:-default}`
      ",
    )
    .args(["--evaluate", "bar::x"])
    .stdout("default")
    .success();
}

#[test]
fn unexport_doesnt_override_parameter_export_in_interpolation() {
  Test::new()
    .justfile(
      "
        unexport JUST_TEST_VARIABLE

        recipe $JUST_TEST_VARIABLE:
          @echo {{ `echo ${JUST_TEST_VARIABLE:-default}` }}
      ",
    )
    .args(["recipe", "value"])
    .stdout("value\n")
    .success();
}
