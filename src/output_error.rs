use super::*;

#[derive(Debug)]
pub(crate) enum OutputError {
  /// Non-zero exit code
  Code(i32),
  /// Interrupted by signal
  Interrupted(Signal),
  /// Terminated by signal
  Signal(i32),
  /// Failed to spawn process.
  Spawn {
    program: String,
    spawn_error: SpawnError,
  },
  /// Unknown failure
  Unknown,
  /// Stdout not UTF-8
  Utf8(str::Utf8Error),
}

impl OutputError {
  pub(crate) fn result_from_exit_status(exit_status: ExitStatus) -> Result<(), Self> {
    match exit_status.code() {
      Some(0) => Ok(()),
      Some(code) => Err(Self::Code(code)),
      None => match Platform::signal_from_exit_status(exit_status) {
        Some(signal) => Err(Self::Signal(signal)),
        None => Err(Self::Unknown),
      },
    }
  }
}

impl Display for OutputError {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Code(code) => write!(f, "process exited with status code {code}"),
      Self::Interrupted(signal) => write!(
        f,
        "process succeeded but `just` was interrupted by signal {signal}"
      ),
      Self::Signal(signal) => write!(f, "process terminated by signal {signal}"),
      Self::Spawn {
        program,
        spawn_error,
      } => write!(f, "could not execute `{program}`: {spawn_error}"),
      Self::Unknown => write!(f, "process experienced an unknown failure"),
      Self::Utf8(err) => write!(f, "could not convert process stdout to UTF-8: {err}"),
    }
  }
}
