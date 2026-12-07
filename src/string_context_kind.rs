#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum StringContextKind {
  EnvKey,
  Function,
  Setting,
  TimestampAttribute,
  WorkingDirectoryAttribute,
}
