use super::*;

#[test]
fn backtick_recipe_shell_not_found_error_message() {
  Test::new()
    .justfile(
      "
        bar := `echo bar`

        foo:
          echo {{bar}}
      ",
    )
    .shell(false)
    .args(["--shell", "NOT_A_REAL_SHELL"])
    .stderr_regex(
      "error: backtick could not be run because just could not find the shell \
      `NOT_A_REAL_SHELL`:\n.*",
    )
    .failure();
}

#[test]
fn missing_working_directory_backtick_error() {
  Test::new()
    .justfile(
      "
        set working-directory := 'bar'

        x := `echo foo`
      ",
    )
    .args(["--evaluate", "x"])
    .stderr_regex(
      "error: backtick could not be run: could not access working directory `.*bar`: .*",
    )
    .failure();
}

#[test]
fn missing_working_directory_edit_error() {
  Test::new()
    .justfile("foo:")
    .args([
      "--justfile",
      "justfile",
      "--working-directory",
      "bar",
      "--edit",
    ])
    .env("VISUAL", "cat")
    .stderr_regex(
      "error: editor `cat` invocation failed: could not access working directory `.*bar`: .*\n",
    )
    .failure();
}

#[test]
fn missing_working_directory_recipe_error() {
  Test::new()
    .justfile(
      "
        set working-directory := 'bar'

        foo:
          @echo foo
      ",
    )
    .stderr_regex(
      "error: recipe `foo` could not be run: could not access working directory `.*bar`: .*\n",
    )
    .failure();
}

#[test]
fn missing_working_directory_shebang_error() {
  Test::new()
    .justfile(
      "
        set working-directory := 'bar'

        foo:
          #!baz
      ",
    )
    .stderr_regex(
      "error: recipe `foo` with shebang `#!baz` execution error: \
      could not access working directory `.*bar`: .*\n",
    )
    .failure();
}

#[test]
fn recipe_shell_not_found_error_message() {
  Test::new()
    .justfile(
      "
        foo:
          @echo bar
      ",
    )
    .shell(false)
    .args(["--shell", "NOT_A_REAL_SHELL"])
    .stderr_regex(
      "error: recipe `foo` could not be run because just could not find the shell \
      `NOT_A_REAL_SHELL`: .*\n",
    )
    .failure();
}

#[test]
fn shell_function_shell_not_found_error_message() {
  Test::new()
    .justfile("x := shell('echo bar')")
    .shell(false)
    .args(["--shell", "NOT_A_REAL_SHELL", "--evaluate", "x"])
    .stderr_regex("error: shell command failed: could not execute `NOT_A_REAL_SHELL`: .*")
    .failure();
}

#[test]
#[cfg(unix)]
fn working_directory_is_file_recipe_error() {
  Test::new()
    .justfile(
      "
        set working-directory := 'bar'

        foo:
          @echo foo
      ",
    )
    .write("bar", "")
    .stderr_regex(
      "error: recipe `foo` could not be run: could not access working directory `.*bar`: .*\n",
    )
    .failure();
}
