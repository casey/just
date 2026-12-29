use super::*;

#[derive(Debug)]
pub(crate) struct Scope<'a> {
  bindings: BTreeMap<Number, Binding>,
  complete: bool,
  module: bool,
  parent: Option<&'a Self>,
}

impl<'a> Scope<'a> {
  pub(crate) fn child(&'a self) -> Self {
    Self {
      bindings: BTreeMap::new(),
      complete: true,
      module: false,
      parent: Some(self),
    }
  }

  pub(crate) fn incomplete_child(&'a self, module: bool) -> Self {
    Self {
      complete: false,
      module,
      ..self.child()
    }
  }

  pub(crate) fn complete(&mut self) {
    self.complete = true;
  }

  pub(crate) fn root() -> Self {
    static PRELUDE: LazyLock<Vec<Arc<Source>>> = LazyLock::new(|| {
      constants()
        .keys()
        .map(|key| {
          Arc::new(Source {
            path: "PRELUDE".into(),
            text: (*key).into(),
          })
        })
        .collect()
    });

    let mut root = Self {
      bindings: BTreeMap::new(),
      complete: true,
      module: false,
      parent: None,
    };

    for (i, (key, value)) in constants().iter().enumerate() {
      root.bind(Binding {
        attributes: AttributeSet::new(),
        eager: false,
        export: false,
        file_depth: 0,
        name: Name {
          token: Token {
            column: 0,
            kind: TokenKind::Identifier,
            length: key.len(),
            line: 0,
            offset: 0,
            source: PRELUDE[i].clone(),
          },
        },
        number: Numerator::constant(i),
        private: false,
        value: (*value).into(),
      });
    }

    root
  }

  pub(crate) fn bind(&mut self, binding: Binding) {
    self.bindings.insert(binding.number, binding);
  }

  pub(crate) fn binding(&self, number: Number) -> Option<&Binding> {
    if let Some(binding) = self.bindings.get(&number) {
      Some(binding)
    } else {
      self.parent?.binding(number)
    }
  }

  pub(crate) fn value(&self, number: Number) -> Option<&Value> {
    Some(&self.binding(number)?.value)
  }

  pub(crate) fn bindings(&self) -> impl Iterator<Item = &Binding> {
    self.bindings.values()
  }

  pub(crate) fn exports(&self) -> impl Iterator<Item = &Binding> {
    self
      .bindings
      .values()
      .filter(|binding| self.complete && binding.export)
  }

  pub(crate) fn is_module(&self) -> bool {
    self.module
  }

  pub(crate) fn parent(&self) -> Option<&'a Self> {
    self.parent
  }
}
