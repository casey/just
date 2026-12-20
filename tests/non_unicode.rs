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
