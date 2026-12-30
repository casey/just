use super::*;

#[derive(Debug)]
pub(crate) struct Compilation {
  pub(crate) asts: HashMap<(Modulepath, Utf8PathBuf), Ast>,
  pub(crate) overrides: HashMap<Number, String>,
  pub(crate) root: Module,
}

impl Compilation {
  pub(crate) fn root_ast(&self) -> &Ast {
    self
      .asts
      .get(&(Modulepath::default(), self.root.source.clone()))
      .unwrap()
  }
}
