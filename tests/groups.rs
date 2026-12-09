use super::*;

#[test]
fn list_group_unknown() {
  Test::new()
    .justfile(
      "
        [group('foo')]
        a:
      ",
    )
    .args(["--list", "--group", "bar"])
    .stderr("error: justfile does not contain group `bar`\n")
    .failure();
}

#[test]
fn list_group() {
  Test::new()
    .justfile(
      "
        [group('alpha')]
        a:
        [group('alpha')]
        [group('beta')]
        b:
        c:
        [group('beta')]
        d:
      ",
    )
    .args(["--list", "--group", "alpha"])
    .stdout(
      "
        Available recipes:
            [alpha]
            a
            b
      ",
    )
    .success();
}

#[test]
fn list_multiple_groups() {
  Test::new()
    .justfile(
      "
        [group('alpha')]
        a:
        [group('alpha')]
        [group('beta')]
        b:
        c:
        [group('beta')]
        d:
        [group('gamma')]
        e:
      ",
    )
    .args([
      "--list", "--group", "alpha", "--group", "beta", "--group", "gamma",
    ])
    .stdout(
      "
        Available recipes:
            [alpha]
            a
            b

            [beta]
            b
            d

            [gamma]
            e
      ",
    )
    .success();
}

#[test]
fn list_with_groups() {
  Test::new()
    .justfile(
      "
        [group('alpha')]
        a:
        # Doc comment
        [group('alpha')]
        [group('beta')]
        b:
        c:
        [group('multi word group')]
        d:
        [group('alpha')]
        e:
        [group('beta')]
        [group('alpha')]
        f:
      ",
    )
    .arg("--list")
    .stdout(
      "
        Available recipes:
            c

            [alpha]
            a
            b # Doc comment
            e
            f

            [beta]
            b # Doc comment
            f

            [multi word group]
            d
      ",
    )
    .success();
}

#[test]
fn list_with_groups_unsorted() {
  Test::new()
    .justfile(
      "
        [group('beta')]
        [group('alpha')]
        f:

        [group('alpha')]
        e:

        [group('multi word group')]
        d:

        c:

        # Doc comment
        [group('alpha')]
        [group('beta')]
        b:

        [group('alpha')]
        a:

      ",
    )
    .args(["--list", "--unsorted"])
    .stdout(
      "
        Available recipes:
            c

            [alpha]
            f
            e
            b # Doc comment
            a

            [beta]
            f
            b # Doc comment

            [multi word group]
            d
      ",
    )
    .success();
}

#[test]
fn list_with_groups_unsorted_group_order() {
  Test::new()
    .justfile(
      "
        [group('y')]
        [group('x')]
        f:

        [group('b')]
        b:

        [group('a')]
        e:

        c:
      ",
    )
    .args(["--list", "--unsorted"])
    .stdout(
      "
        Available recipes:
            c

            [x]
            f

            [y]
            f

            [b]
            b

            [a]
            e
      ",
    )
    .success();
}

#[test]
fn list_groups() {
  Test::new()
    .justfile(
      "
        [group('B')]
        bar:

        [group('A')]
        [group('B')]
        foo:

      ",
    )
    .args(["--groups"])
    .stdout(
      "
        Recipe groups:
            A
            B
      ",
    )
    .success();
}

#[test]
fn list_groups_with_custom_prefix() {
  Test::new()
    .justfile(
      "
        [group('B')]
        foo:

        [group('A')]
        [group('B')]
        bar:
      ",
    )
    .args(["--groups", "--list-prefix", "..."])
    .stdout(
      "
        Recipe groups:
        ...A
        ...B
      ",
    )
    .success();
}

#[test]
fn list_groups_with_shorthand_syntax() {
  Test::new()
    .justfile(
      "
        [group: 'B']
        foo:

        [group: 'A', group: 'B']
        bar:
      ",
    )
    .arg("--groups")
    .stdout(
      "
        Recipe groups:
            A
            B
      ",
    )
    .success();
}

#[test]
fn list_groups_unsorted() {
  Test::new()
    .justfile(
      "
        [group: 'Z']
        baz:

        [group: 'B']
        foo:

        [group: 'A', group: 'B']
        bar:
      ",
    )
    .args(["--groups", "--unsorted"])
    .stdout(
      "
        Recipe groups:
            Z
            B
            A
      ",
    )
    .success();
}

#[test]
fn list_groups_private_unsorted() {
  Test::new()
    .justfile(
      "
        [private]
        [group: 'A']
        foo:

        [group: 'B']
        bar:

        [group: 'A']
        baz:
      ",
    )
    .args(["--groups", "--unsorted"])
    .stdout(
      "
        Recipe groups:
            B
            A
      ",
    )
    .success();
}

#[test]
fn list_groups_private() {
  Test::new()
    .justfile(
      "
        [private]
        [group: 'A']
        foo:

        [group: 'B']
        bar:
      ",
    )
    .args(["--groups", "--unsorted"])
    .stdout(
      "
        Recipe groups:
            B
      ",
    )
    .success();
}

#[test]
fn list_groups_include_private() {
  Test::new()
    .justfile(
      "
        [private]
        [group: 'A']
        foo:

        [group: 'B']
        bar:
      ",
    )
    .args(["--groups", "--include-private"])
    .stdout(
      "
        Recipe groups:
            A
            B
      ",
    )
    .success();
}

#[test]
fn list_private_group_unknown() {
  Test::new()
    .justfile(
      "
        [private]
        [group: 'A']
        foo:
      ",
    )
    .args(["--list", "--group", "A"])
    .stderr("error: justfile does not contain group `A`\n")
    .failure();
}

#[test]
fn list_private_group_include_private() {
  Test::new()
    .justfile(
      "
        [private]
        [group: 'A']
        foo:

        [group: 'B']
        bar:
      ",
    )
    .args(["--list", "--group", "A", "--include-private"])
    .stdout(
      "
        Available recipes:
            [A]
            foo
      ",
    )
    .success();
}

#[test]
fn list_group_with_submodules() {
  Test::new()
    .justfile(
      "
        [group('foo')]
        a:

        b:

        mod bar
      ",
    )
    .write(
      "bar.just",
      "
        c:
        d:
      ",
    )
    .args(["--list", "--group", "foo", "--list-submodules"])
    .stdout(
      "
        Available recipes:
            [foo]
            a
      ",
    )
    .success();
}

#[test]
fn reject_extra_arguments() {
  Test::new()
    .justfile(
      "
        [group('foo')]
        bar:
      ",
    )
    .args(["--groups", "baz"])
    .stderr("error: `--groups` used with unexpected argument: `baz`\n")
    .failure();
}

#[test]
fn forbid_duplicate_groups() {
  Test::new()
    .justfile(
      "
        [group('a')]
        [group('a')]
        foo:
      ",
    )
    .stderr(
      "
        error: `[group('a')]` attribute first used on line 1 is duplicated on line 2
         ——▶ justfile:2:2
          │
        2 │ [group('a')]
          │  ^^^^^
      ",
    )
    .failure();
}
