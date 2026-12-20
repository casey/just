use super::*;

#[test]
fn import_succeeds() {
  Test::new()
    .write(
      "import.justfile",
      "
        b:
          @echo B
      ",
    )
    .justfile(
      "
        import './import.justfile'

        a: b
          @echo A
      ",
    )
    .arg("a")
    .stdout("B\nA\n")
    .success();
}

#[test]
fn import_with_non_x_string_prefix_is_an_error() {
  Test::new()
    .justfile(r#"import foo"bar.just""#)
    .stderr(
      r#"
        error: expected keyword `x` but found identifier `foo`
         ——▶ justfile:1:8
          │
        1 │ import foo"bar.just"
          │        ^^^
      "#,
    )
    .failure();
}

#[test]
fn missing_import_file_error() {
  Test::new()
    .justfile(
      "
        import './import.justfile'

        a:
          @echo A
      ",
    )
    .arg("a")
    .stderr(
      "
        error: could not find source file for import
         ——▶ justfile:1:8
          │
        1 │ import './import.justfile'
          │        ^^^^^^^^^^^^^^^^^^^
      ",
    )
    .failure();
}

#[test]
fn missing_optional_imports_are_ignored() {
  Test::new()
    .justfile(
      "
        import? './import.justfile'

        a:
          @echo A
      ",
    )
    .arg("a")
    .stdout("A\n")
    .success();
}

#[test]
fn trailing_spaces_after_import_are_ignored() {
  Test::new()
    .write("import.justfile", "")
    .justfile(
      "
        import './import.justfile'\x20
        a:
          @echo A
      ",
    )
    .stdout("A\n")
    .success();
}

#[test]
fn import_after_recipe() {
  Test::new()
    .write(
      "import.justfile",
      "
        a:
          @echo A
      ",
    )
    .justfile(
      "
        b: a
        import './import.justfile'
      ",
    )
    .stdout("A\n")
    .success();
}

#[test]
fn circular_import() {
  Test::new()
    .justfile("import 'a'")
    .write("a", "import 'b'")
    .write("b", "import 'a'")
    .stderr_regex(path_for_regex(
      "error: import `.*/a` in `.*/b` is circular\n",
    ))
    .failure();
}

#[test]
fn import_recipes_are_not_default() {
  Test::new()
    .write("import.justfile", "bar:")
    .justfile("import './import.justfile'")
    .stderr("error: justfile contains no default recipe\n")
    .failure();
}

#[test]
fn listed_recipes_in_imports_are_in_load_order() {
  Test::new()
    .justfile(
      "
        import './import.justfile'
        foo:
      ",
    )
    .write("import.justfile", "bar:")
    .args(["--list", "--unsorted"])
    .stdout(
      "
        Available recipes:
            foo
            bar
      ",
    )
    .success();
}

#[test]
fn recipes_in_import_are_overridden_by_recipes_in_parent() {
  Test::new()
    .write(
      "import.justfile",
      "
        a:
          @echo IMPORT
      ",
    )
    .justfile(
      "
        a:
          @echo ROOT

        import './import.justfile'

        set allow-duplicate-recipes
      ",
    )
    .arg("a")
    .stdout("ROOT\n")
    .success();
}

#[test]
fn variables_in_import_are_overridden_by_variables_in_parent() {
  Test::new()
    .write(
      "import.justfile",
      "
        f := 'foo'
      ",
    )
    .justfile(
      "
        f := 'bar'

        import './import.justfile'

        set allow-duplicate-variables

        a:
          @echo {{f}}
      ",
    )
    .arg("a")
    .stdout("bar\n")
    .success();
}

#[test]
fn import_paths_beginning_with_tilde_are_expanded_to_homdir() {
  if cfg!(windows) {
    return;
  }
  Test::new()
    .write(
      "foobar/mod.just",
      "
        foo:
         @echo FOOBAR
      ",
    )
    .justfile(
      "
        import '~/mod.just'
      ",
    )
    .arg("foo")
    .stdout("FOOBAR\n")
    .env("HOME", "foobar")
    .success();
}

#[test]
fn imports_dump_correctly() {
  Test::new()
    .write("import.justfile", "")
    .justfile(
      "
        import './import.justfile'
      ",
    )
    .arg("--dump")
    .stdout("import './import.justfile'\n")
    .success();
}

#[test]
fn optional_imports_dump_correctly() {
  Test::new()
    .write("import.justfile", "")
    .justfile(
      "
        import? './import.justfile'
      ",
    )
    .arg("--dump")
    .stdout("import? './import.justfile'\n")
    .success();
}

#[test]
fn imports_in_root_run_in_justfile_directory() {
  Test::new()
    .write(
      "foo/import.justfile",
      "
        bar:
         @cat baz
      ",
    )
    .write("baz", "BAZ")
    .justfile(
      "
        import 'foo/import.justfile'
      ",
    )
    .arg("bar")
    .stdout("BAZ")
    .success();
}

#[test]
fn imports_in_submodules_run_in_submodule_directory() {
  Test::new()
    .justfile("mod foo")
    .write("foo/mod.just", "import 'import.just'")
    .write(
      "foo/import.just",
      "
        bar:
         @cat baz
      ",
    )
    .write("foo/baz", "BAZ")
    .arg("foo")
    .arg("bar")
    .stdout("BAZ")
    .success();
}

#[test]
fn nested_import_paths_are_relative_to_containing_submodule() {
  Test::new()
    .justfile("import 'foo/import.just'")
    .write("foo/import.just", "import 'bar.just'")
    .write(
      "foo/bar.just",
      "
        bar:
         @echo BAR
      ",
    )
    .arg("bar")
    .stdout("BAR\n")
    .success();
}

#[test]
fn recipes_in_nested_imports_run_in_parent_module() {
  Test::new()
    .justfile("import 'foo/import.just'")
    .write("foo/import.just", "import 'bar/import.just'")
    .write(
      "foo/bar/import.just",
      "
        bar:
         @cat baz
      ",
    )
    .write("baz", "BAZ")
    .arg("bar")
    .stdout("BAZ")
    .success();
}

#[test]
fn shebang_recipes_in_imports_in_root_run_in_justfile_directory() {
  Test::new()
    .write(
      "foo/import.justfile",
      "
        bar:
         #!/usr/bin/env bash
         cat baz
      ",
    )
    .write("baz", "BAZ")
    .justfile(
      "
        import 'foo/import.justfile'
      ",
    )
    .arg("bar")
    .stdout("BAZ")
    .success();
}

#[test]
fn recipes_imported_in_root_run_in_command_line_provided_working_directory() {
  Test::new()
    .justfile("")
    .write(
      "subdir/b.justfile",
      "
        @b:
          cat baz
      ",
    )
    .write(
      "subdir/a.justfile",
      "
        import 'b.justfile'
        @a: b
          cat baz
      ",
    )
    .write("baz", "BAZ")
    .args([
      "--working-directory",
      ".",
      "--justfile",
      "subdir/a.justfile",
    ])
    .stdout("BAZBAZ")
    .success();
}

#[test]
fn reused_import_are_allowed() {
  Test::new()
    .justfile(
      "
        import 'a'
        import 'b'

        bar:
      ",
    )
    .write("a", "import 'c'")
    .write("b", "import 'c'")
    .write("c", "")
    .success();
}

#[test]
fn multiply_imported_items_do_not_conflict() {
  Test::new()
    .justfile(
      "
        import 'a.just'
        import 'a.just'
        foo: bar
      ",
    )
    .write(
      "a.just",
      "
        x := 'y'

        @bar:
          echo hello
      ",
    )
    .stdout("hello\n")
    .success();
}

#[test]
fn nested_multiply_imported_items_do_not_conflict() {
  Test::new()
    .justfile(
      "
        import 'a.just'
        import 'b.just'
        foo: bar
      ",
    )
    .write("a.just", "import 'c.just'")
    .write("b.just", "import 'c.just'")
    .write(
      "c.just",
      "
        x := 'y'

        @bar:
          echo hello
      ",
    )
    .stdout("hello\n")
    .success();
}

#[test]
fn glob_import() {
  Test::new()
    .justfile(
      "
        import glob 'foo/*.just'
      ",
    )
    .write("foo/a.just", "d:\n\nc:")
    .write("foo/b.just", "b:\n\na:")
    .write("foo/c.txt", "^")
    .write("foo/.d.just", "^")
    .args(["--list", "--unsorted"])
    .unstable()
    .stdout(
      "
        Available recipes:
            d
            c
            b
            a
      ",
    )
    .success();
}

#[test]
fn glob_import_is_unstable() {
  Test::new()
    .justfile("import glob 'foo/*.just'")
    .write("foo/a.just", "a:")
    .stderr_regex("error: glob imports are currently unstable,.*")
    .failure();
}

#[test]
fn glob_import_star_directory() {
  Test::new()
    .justfile(
      "
        import glob 'foo/*/justfile'
      ",
    )
    .write("foo/a/justfile", "a:")
    .write("foo/b/bar", "^")
    .write("foo/c", "^")
    .write("foo/d/justfile", "d:")
    .arg("--summary")
    .unstable()
    .stdout("a d\n")
    .success();
}

#[test]
fn glob_import_matching_importing_file_is_circular() {
  Test::new()
    .justfile("import glob '*'")
    .unstable()
    .stderr_regex(path_for_regex(
      "error: import `.*/justfile` in `.*/justfile` is circular\n",
    ))
    .failure();
}

#[test]
fn glob_import_without_matches_is_an_error() {
  Test::new()
    .justfile(
      "
        import glob 'foo/*.just'
      ",
    )
    .unstable()
    .stderr(
      "
        error: could not find source file for import
         ——▶ justfile:1:13
          │
        1 │ import glob 'foo/*.just'
          │             ^^^^^^^^^^^^
      ",
    )
    .failure();
}

#[test]
fn optional_glob_import_without_matches_is_ignored() {
  Test::new()
    .justfile(
      "
        import? glob 'foo/*.just'

        foo:
      ",
    )
    .arg("--summary")
    .unstable()
    .stdout("foo\n")
    .success();
}

#[test]
fn glob_import_matching_directory_is_an_error() {
  Test::new()
    .justfile(
      "
        import glob 'foo/*'
      ",
    )
    .create_dir("foo/bar")
    .unstable()
    .stderr_regex(
      "error: glob import matched non-file `.*foo.bar`\n(.|\n)*import glob 'foo/\\*'(.|\n)*",
    )
    .failure();
}

#[test]
fn glob_import_parse_error() {
  Test::new()
    .justfile(
      "
        import glob 'foo/**/bar'
      ",
    )
    .unstable()
    .stderr(
      "
        error: failed to parse glob: `**` is reserved
         ——▶ justfile:1:13
          │
        1 │ import glob 'foo/**/bar'
          │             ^^^^^^^^^^^^
      ",
    )
    .failure();
}

#[test]
fn glob_imports_dump_correctly() {
  Test::new()
    .justfile(
      "
        import? glob 'foo/*.just'
      ",
    )
    .arg("--dump")
    .unstable()
    .stdout("import? glob 'foo/*.just'\n")
    .success();
}

#[test]
fn glob_import_paths_beginning_with_tilde_are_expanded_to_homdir() {
  if cfg!(windows) {
    return;
  }
  Test::new()
    .justfile(
      "
        import glob '~/*.just'
      ",
    )
    .write("foobar/mod.just", "foo:")
    .arg("--summary")
    .env("HOME", "foobar")
    .unstable()
    .stdout("foo\n")
    .success();
}

#[test]
fn shell_expanded_glob_import_is_an_error() {
  Test::new()
    .justfile(
      "
        import glob x'foo/*.just'
      ",
    )
    .unstable()
    .stderr(
      "
        error: glob patterns cannot be shell-expanded strings
         ——▶ justfile:1:14
          │
        1 │ import glob x'foo/*.just'
          │              ^^^^^^^^^^^^
      ",
    )
    .failure();
}
