use super::*;

#[test]
fn file_is_loaded() {
  Test::new()
    .justfile(
      "
        [dotenv(path='.' + environment + '.env')]
        @foo environment:
          echo $KEY {{ env('KEY') }}
      ",
    )
    .write(".staging.env", "KEY=bar")
    .args(["foo", "staging"])
    .stdout("bar bar\n")
    .success();
}

#[test]
fn missing_file_is_an_error() {
  Test::new()
    .justfile(
      "
        [dotenv(path='.env')]
        foo:
      ",
    )
    .stderr_regex(r"error: I/O error at `.*\.env`: .*\n")
    .failure();
}

#[test]
fn path_is_required() {
  Test::new()
    .justfile(
      "
        [dotenv]
        foo:
      ",
    )
    .stderr(
      "
        error: attribute `[dotenv]` requires key `path`
         ——▶ justfile:1:2
          │
        1 │ [dotenv]
          │  ^^^^^^
      ",
    )
    .failure();
}

#[test]
fn no_dotenv_skips_loading() {
  Test::new()
    .justfile(
      "
        [dotenv(path='.env')]
        @foo:
          echo ${KEY:-default}
      ",
    )
    .write(".env", "KEY=bar")
    .arg("--no-dotenv")
    .stdout("default\n")
    .success();
}

#[test]
fn dotenv_override_is_honored() {
  Test::new()
    .justfile(
      "
        set dotenv-override

        [dotenv(path='foo.env')]
        @foo:
          echo $KEY
      ",
    )
    .write("foo.env", "KEY=file")
    .env("KEY", "environment")
    .stdout("file\n")
    .success();
}

#[test]
fn working_directory_setting_is_honored() {
  Test::new()
    .justfile(
      "
        set working-directory := 'foo'

        [dotenv(path='.env')]
        @bar:
          echo $KEY
      ",
    )
    .write("foo/.env", "KEY=baz")
    .stdout("baz\n")
    .success();
}

#[test]
fn list_path_is_an_error() {
  Test::new()
    .justfile(
      "
        set lists

        [dotenv(path=['foo', 'bar'])]
        baz:
      ",
    )
    .unstable()
    .stderr(
      r#"
        error: list value ["foo", "bar"] used as a `[dotenv]` attribute path
         ——▶ justfile:3:2
          │
        3 │ [dotenv(path=['foo', 'bar'])]
          │  ^^^^^^
      "#,
    )
    .failure();
}

#[test]
fn dump() {
  Test::new()
    .justfile(
      "
        [dotenv(path = '.env')]
        foo:
      ",
    )
    .arg("--dump")
    .stdout(
      "
        [dotenv(path='.env')]
        foo:
      ",
    )
    .success();
}
