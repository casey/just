use super::*;

#[derive(Debug)]
pub(crate) struct Compilation {
  pub(crate) asts: HashMap<(Modulepath, Utf8PathBuf), Ast>,
  pub(crate) justfile: Justfile,
  pub(crate) overrides: HashMap<Number, String>,
  pub(crate) root: Utf8PathBuf,
}

impl Compilation {
  pub(crate) fn root_ast(&self) -> &Ast {
    self
      .asts
      .get(&(Modulepath::default(), self.root.clone()))
      .unwrap()
  }
}
