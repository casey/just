use {super::*, std::os::unix::ffi::OsStrExt};

#[test]
fn non_unicode_invocation_directory_is_an_error() {
  let dir = OsStr::from_bytes(b"foo\xff");

  Test::new()
    .create_dir(dir)
    .current_dir(dir)
    .stderr_regex("^error: current directory is not valid unicode: `.*/foo\u{FFFD}`\n$")
    .failure();
}

#[test]
fn non_unicode_sibling_files_are_ignored() {
  Test::new()
    .justfile("foo:\n echo bar")
    .write(OsStr::from_bytes(b"foo\xff"), "")
    .stdout("bar\n")
    .stderr("echo bar\n")
    .success();
}

#[test]
fn glob_import_matching_non_unicode_path_is_an_error() {
  Test::new()
    .justfile("import glob '*.just'")
    .write(OsStr::from_bytes(b"foo\xff.just"), "")
    .write(OsStr::from_bytes(b"foo\xff.txt"), "")
    .unstable()
    .stderr_regex("error: glob import matched non-unicode path `.*/foo\u{FFFD}.just`\n(.|\n)*")
    .failure();
}
