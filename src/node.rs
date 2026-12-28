use super::*;

/// Methods common to all AST nodes. Currently only used in parser unit tests.
pub(crate) trait Node {
  /// Construct an untyped tree of atoms representing this Node. This function,
  /// and `Tree` type, are only used in parser unit tests.
  fn tree(&self) -> Tree;
}

impl Node for Ast {
  fn tree(&self) -> Tree {
    Tree::atom("justfile")
      .extend(
        self
          .items
          .iter()
          .filter(|item| !matches!(item, Item::Newline))
          .map(Node::tree),
      )
      .extend(self.warnings.iter().map(Node::tree))
  }
}

impl Node for Item {
  fn tree(&self) -> Tree {
    match self {
      Self::Alias(alias) => alias.tree(),
      Self::Assignment(assignment) => assignment.tree(),
      Self::Comment(comment) => comment.tree(),
      Self::Import {
        glob,
        optional,
        relative,
        ..
      } => {
        let mut tree = Tree::atom("import");

        if *optional {
          tree = tree.push("?");
        }

        if *glob {
          tree = tree.push("glob");
        }

        tree.push(format!("{relative}"))
      }
      Self::Module {
        ast,
        name,
        optional,
        relative,
        ..
      } => {
        let mut tree = Tree::atom("mod");

        if *optional {
          tree = tree.push("?");
        }

        tree = tree.push(name.lexeme());

        if let Some(relative) = relative {
          tree = tree.push(format!("{relative}"));
        }

        if let Some(ast) = ast {
          tree = tree.push(ast.tree());
        }

        tree
      }
      Self::Newline => unreachable!(),
      Self::Function(function) => {
        let mut tree = Tree::atom("function");
        tree.push_mut(function.name.lexeme());
        for (name, _number) in &function.parameters {
          tree.push_mut(name.lexeme());
        }
        tree.push_mut(function.body.tree());
        tree
      }
      Self::Recipe(recipe) => recipe.tree(),
      Self::Setting(set) => set.tree(),
      Self::Unexport { name, .. } => {
        let mut unexport = Tree::atom(Keyword::Unexport.lexeme());
        unexport.push_mut(name.lexeme().replace('-', "_"));
        unexport
      }
    }
  }
}

impl Node for Namepath {
  fn tree(&self) -> Tree {
    match self.components() {
      1 => Tree::atom(self.last().lexeme()),
      _ => Tree::list(
        self
          .iter()
          .map(|name| Tree::atom(Cow::Borrowed(name.lexeme()))),
      ),
    }
  }
}

impl Node for UnresolvedAlias {
  fn tree(&self) -> Tree {
    let target = self.target.tree();

    Tree::atom(Keyword::Alias.lexeme())
      .push(self.name.lexeme())
      .push(target)
  }
}

impl Node for Assignment {
  fn tree(&self) -> Tree {
    if self.export {
      Tree::atom("assignment")
        .push("#")
        .push(Keyword::Export.lexeme())
    } else {
      Tree::atom("assignment")
    }
    .push(self.name.lexeme())
    .push(self.value.tree())
  }
}

impl Node for Expression {
  fn tree(&self) -> Tree {
    match self {
      Self::And { lhs, rhs } => Tree::atom("&&").push(lhs.tree()).push(rhs.tree()),
      Self::Assert {
        condition, message, ..
      } => {
        let mut tree = Tree::atom(Keyword::Assert.lexeme()).push(condition.tree());
        if let Some(message) = message {
          tree = tree.push(message.tree());
        }
        tree
      }
      Self::Backtick { contents, .. } => Tree::atom("backtick").push(Tree::string(contents)),
      Self::Call { name, arguments } => {
        let mut tree = Tree::atom("call");
        tree.push_mut(name.lexeme());
        for arg in arguments {
          tree.push_mut(arg.tree());
        }
        tree
      }
      Self::Comparison {
        lhs, operator, rhs, ..
      } => Tree::atom(operator.to_string())
        .push(lhs.tree())
        .push(rhs.tree()),
      Self::Concatenation { lhs, rhs, .. } => Tree::atom("+").push(lhs.tree()).push(rhs.tree()),
      Self::ListConcatenation { lhs, rhs, .. } => {
        Tree::atom("++").push(lhs.tree()).push(rhs.tree())
      }
      Self::Conditional {
        condition,
        then,
        otherwise,
      } => {
        let mut tree = Tree::atom(Keyword::If.lexeme());
        tree.push_mut(condition.tree());
        tree.push_mut(then.tree());
        if let Some(otherwise) = otherwise {
          tree.push_mut(otherwise.tree());
        }
        tree
      }
      Self::FormatString { start, expressions } => {
        let mut tree = Tree::atom("format");
        tree.push_mut(Tree::string(&start.cooked));
        for (expression, string) in expressions {
          tree.push_mut(expression.tree());
          tree.push_mut(Tree::string(&string.cooked));
        }
        tree
      }
      Self::Group { contents } => Tree::List(vec![contents.tree()]),
      Self::Join { lhs: None, rhs, .. } => Tree::atom("/").push(rhs.tree()),
      Self::Join {
        lhs: Some(lhs),
        rhs,
        ..
      } => Tree::atom("/").push(lhs.tree()).push(rhs.tree()),
      Self::List { elements, .. } => {
        let mut tree = Tree::atom("list");
        for element in elements {
          tree.push_mut(element.tree());
        }
        tree
      }
      Self::Not { operand } => Tree::atom("!").push(operand.tree()),
      Self::Or { lhs, rhs } => Tree::atom("||").push(lhs.tree()).push(rhs.tree()),
      Self::StringLiteral {
        string_literal: StringLiteral { cooked, .. },
      } => Tree::string(cooked),
      Self::Variable { name, .. } => Tree::atom(name.lexeme()),
    }
  }
}

impl Node for UnresolvedRecipe {
  fn tree(&self) -> Tree {
    let mut t = Tree::atom("recipe");

    if self.quiet {
      t.push_mut("#");
      t.push_mut("quiet");
    }

    if let Some(doc) = &self.doc {
      t.push_mut(Tree::string(doc));
    }

    t.push_mut(self.name.lexeme());

    if !self.parameters.is_empty() {
      let mut params = Tree::atom("params");

      for parameter in &self.parameters {
        if let Some(prefix) = parameter.kind.prefix() {
          params.push_mut(prefix);
        }

        params.push_mut(parameter.tree());
      }

      t.push_mut(params);
    }

    if !self.dependencies.is_empty() {
      let mut dependencies = Tree::atom("deps");
      let mut subsequents = Tree::atom("sups");

      for (i, dependency) in self.dependencies.iter().enumerate() {
        let mut d = dependency.recipe.tree();

        for argument in &dependency.arguments {
          if argument.starred {
            d.push_mut(Tree::atom("*"));
          }

          d.push_mut(argument.expression.tree());
        }

        if i < self.priors {
          dependencies.push_mut(d);
        } else {
          subsequents.push_mut(d);
        }
      }

      if let Tree::List(_) = dependencies {
        t.push_mut(dependencies);
      }

      if let Tree::List(_) = subsequents {
        t.push_mut(subsequents);
      }
    }

    if !self.body.is_empty() {
      t.push_mut(Tree::atom("body").extend(self.body.iter().map(Node::tree)));
    }

    t
  }
}

impl Node for Parameter {
  fn tree(&self) -> Tree {
    let mut children = vec![Tree::atom(self.name.lexeme())];

    if let Some(default) = &self.default {
      children.push(default.tree());
    }

    Tree::List(children)
  }
}

impl Node for Line {
  fn tree(&self) -> Tree {
    Tree::list(self.fragments.iter().map(Node::tree))
  }
}

impl Node for Fragment {
  fn tree(&self) -> Tree {
    match self {
      Self::Text { token } => Tree::string(token.lexeme()),
      Self::Interpolation { expression } => Tree::List(vec![expression.tree()]),
    }
  }
}

impl Node for Set {
  fn tree(&self) -> Tree {
    let mut set = Tree::atom(Keyword::Set.lexeme());
    set.push_mut(self.name.lexeme().replace('-', "_"));

    match &self.value {
      Setting::AllowDuplicateRecipes(value)
      | Setting::AllowDuplicateVariables(value)
      | Setting::DefaultList(value)
      | Setting::DefaultScript(value)
      | Setting::DotenvLoad(value)
      | Setting::DotenvOverride(value)
      | Setting::DotenvRequired(value)
      | Setting::Export(value)
      | Setting::Fallback(value)
      | Setting::Guards(value)
      | Setting::IgnoreComments(value)
      | Setting::Lazy(value)
      | Setting::Lists(value)
      | Setting::NoCd(value)
      | Setting::NoExitMessage(value)
      | Setting::PositionalArguments(value)
      | Setting::Quiet(value)
      | Setting::Unstable(value)
      | Setting::WindowsPowerShell(value) => {
        set.push_mut(value.to_string());
      }
      Setting::DotenvCommand(value)
      | Setting::DotenvFilename(value)
      | Setting::DotenvPath(value)
      | Setting::Tempdir(value)
      | Setting::WorkingDirectory(value) => {
        set.push_mut(value.tree());
      }
      Setting::DryRun(value, _)
      | Setting::Indentation(value, _)
      | Setting::MinimumVersion(value) => {
        set.push_mut(Tree::string(&value.cooked));
      }
      Setting::ScriptInterpreter(Interpreter { command, arguments })
      | Setting::Shell(Interpreter { command, arguments })
      | Setting::WindowsShell(Interpreter { command, arguments }) => {
        set.push_mut(command.tree());
        for argument in arguments {
          set.push_mut(argument.tree());
        }
      }
    }

    set
  }
}

impl Node for Warning {
  fn tree(&self) -> Tree {
    unreachable!()
  }
}

impl Node for str {
  fn tree(&self) -> Tree {
    Tree::atom("comment").push(["\"", self, "\""].concat())
  }
}
