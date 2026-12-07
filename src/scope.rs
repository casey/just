use super::*;

#[derive(Debug)]
pub(crate) struct Scope<'run> {
  bindings: BTreeMap<Number, Binding>,
  parent: Option<&'run Self>,
}

impl<'run> Scope<'run> {
  pub(crate) fn child(&'run self) -> Self {
    Self {
      parent: Some(self),
      bindings: BTreeMap::new(),
    }
  }

  pub(crate) fn root() -> Self {
    static PRELUDE: LazyLock<Vec<Arc<SourceFile>>> = LazyLock::new(|| {
      constants()
        .keys()
        .map(|key| {
          Arc::new(SourceFile {
            path: "PRELUDE".into(),
            src: (*key).into(),
          })
        })
        .collect()
    });

    let mut root = Self {
      parent: None,
      bindings: BTreeMap::new(),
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
        prelude: true,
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

  pub(crate) fn parent(&self) -> Option<&'run Self> {
    self.parent
  }
}
