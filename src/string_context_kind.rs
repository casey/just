#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum StringContextKind {
  DotenvAttribute,
  EnvKey,
  Function,
  Setting,
  TimestampAttribute,
  WorkingDirectoryAttribute,
}
