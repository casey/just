use {super::*, CompileErrorKind::*};

pub(crate) struct VariableResolver<'run> {
  assignments: &'run Table<Assignment>,
  bindings: HashMap<String, Number>,
  evaluated: BTreeSet<&'run str>,
  evaluation_order: Vec<Name>,
  functions: &'run Table<FunctionDefinition>,
  overrides: &'run HashMap<Number, String>,
  stack: Vec<&'run str>,
}

impl<'run> VariableResolver<'run> {
  pub(crate) fn resolve_assignments(
    assignments: &mut Table<Assignment>,
    functions: &mut Table<FunctionDefinition>,
  ) -> CompileResult<(HashMap<String, Number>, Vec<Name>)> {
    let overrides = HashMap::new();

    let evaluation_order = {
      let mut resolver = VariableResolver {
        assignments,
        bindings: HashMap::new(),
        evaluated: BTreeSet::new(),
        evaluation_order: Vec::new(),
        functions,
        overrides: &overrides,
        stack: Vec::new(),
      };

      for assignment in assignments.values() {
        resolver.resolve_assignment(assignment)?;
      }

      for function in functions.values() {
        let context = function.parameters.as_slice().into();
        for reference in function.body.references() {
          resolver.resolve_reference(&context, reference)?;
        }
      }

      resolver.evaluation_order
    };

    let bindings = constants()
      .keys()
      .enumerate()
      .map(|(i, key)| ((*key).into(), Numerator::constant(i)))
      .chain(
        assignments
          .values()
          .map(|assignment| (assignment.name.lexeme().into(), assignment.number)),
      )
      .collect::<HashMap<String, Number>>();

    for assignment in assignments.values_mut() {
      assignment.value.resolve_variables(None, &bindings);
    }

    for function in functions.values_mut() {
      function
        .body
        .resolve_variables(Some(&function.parameters.as_slice().into()), &bindings);
    }

    Ok((bindings, evaluation_order))
  }

  pub(crate) fn new(
    assignments: &'run Table<Assignment>,
    bindings: HashMap<String, Number>,
    functions: &'run Table<FunctionDefinition>,
    overrides: &'run HashMap<Number, String>,
  ) -> Self {
    Self {
      assignments,
      bindings,
      evaluated: BTreeSet::new(),
      evaluation_order: Vec::new(),
      functions,
      overrides,
      stack: Vec::new(),
    }
  }

  pub(crate) fn resolve_expression(
    &self,
    expression: &mut Expression,
    context: &ExpressionContext,
    references: &mut HashSet<Number>,
  ) -> CompileResult {
    for reference in expression.references() {
      match reference {
        Reference::Call { name, arguments } => self.resolve_call(name, arguments)?,
        Reference::Variable(variable) => {
          let name = variable.lexeme();
          if context.lookup(name).is_none()
            && !self.assignments.contains_key(name)
            && !constants().contains_key(name)
          {
            return Err(variable.error(UndefinedVariable {
              variable: name.into(),
            }));
          }
        }
      }
    }

    self.collect_references(expression, context, references, &mut HashSet::new());

    expression.resolve_variables(Some(context), &self.bindings);

    Ok(())
  }

  pub(crate) fn collect_references<'a>(
    &'a self,
    expression: &'a Expression,
    context: &ExpressionContext,
    references: &mut HashSet<Number>,
    visited: &mut HashSet<&'a str>,
  ) {
    for reference in expression.references() {
      match reference {
        Reference::Call { name, .. } => {
          if visited.insert(name.lexeme())
            && let Some(function) = self.functions.get(name.lexeme())
          {
            self.collect_references(
              &function.body,
              &function.parameters.as_slice().into(),
              references,
              visited,
            );
          }
        }
        Reference::Variable(variable) => {
          if context.lookup(variable.lexeme()).is_none()
            && let Some(assignment) = self.assignments.get(variable.lexeme())
            && references.insert(assignment.number)
            && !self.overrides.contains_key(&assignment.number)
          {
            self.collect_references(
              &assignment.value,
              &ExpressionContext::new(),
              references,
              visited,
            );
          }
        }
      }
    }
  }

  pub(crate) fn resolve_call(&self, name: &Name, arguments: usize) -> CompileResult {
    let function = name.lexeme();

    let expected = if let Some(function) = self.functions.get(function) {
      function.parameters.len()..=function.parameters.len()
    } else if let Some(function) = function::get(function) {
      function.expected_arguments()
    } else {
      return Err(name.error(UndefinedFunction {
        function: function.into(),
      }));
    };

    if !expected.contains(&arguments) {
      return Err(name.error(FunctionArgumentCountMismatch {
        arguments,
        expected,
        function: function.into(),
      }));
    }

    Ok(())
  }

  fn resolve_assignment(&mut self, assignment: &'run Assignment) -> CompileResult {
    let name = assignment.name.lexeme();

    if self.evaluated.contains(name) {
      return Ok(());
    }

    self.stack.push(name);

    let context = ExpressionContext::new();

    for reference in assignment.value.references() {
      self.resolve_reference(&context, reference)?;
    }

    self.evaluated.insert(name);

    self.evaluation_order.push(assignment.name.clone());

    self.stack.pop();

    Ok(())
  }

  fn resolve_reference(
    &mut self,
    context: &ExpressionContext,
    reference: Reference<'run>,
  ) -> CompileResult {
    match reference {
      Reference::Call { name, arguments } => {
        self.resolve_call(name, arguments)?;
        self.resolve_function_variables(name.lexeme())
      }
      Reference::Variable(name) => self.resolve_variable(context, name),
    }
  }

  fn resolve_function_variables(&mut self, root: &'run str) -> CompileResult {
    let functions = self.functions;

    let mut visited = BTreeSet::new();
    let mut queue = vec![root];

    while let Some(name) = queue.pop() {
      if !visited.insert(name) {
        continue;
      }

      let Some(function) = functions.get(name) else {
        continue;
      };

      let context = function.parameters.as_slice().into();

      for reference in function.body.references() {
        match reference {
          Reference::Call { name, .. } => queue.push(name.lexeme()),
          Reference::Variable(variable) => {
            self.resolve_variable(&context, variable)?;
          }
        }
      }
    }

    Ok(())
  }

  fn resolve_variable(
    &mut self,
    context: &ExpressionContext,
    variable: &'run Name,
  ) -> CompileResult {
    let name = variable.lexeme();

    if context.lookup(name).is_some() {
      return Ok(());
    }

    if self.evaluated.contains(name) {
      return Ok(());
    }

    if self.stack.contains(&name) {
      self.stack.push(name);
      return Err(
        self.assignments[name]
          .name
          .error(CircularVariableDependency {
            variable: name.into(),
            circle: self
              .stack
              .iter()
              .skip_while(|variable| **variable != name)
              .map(|variable| (*variable).into())
              .collect(),
          }),
      );
    }

    if let Some(assignment) = self.assignments.get(name) {
      return self.resolve_assignment(assignment);
    }

    if constants().contains_key(name) {
      return Ok(());
    }

    Err(variable.error(UndefinedVariable {
      variable: name.into(),
    }))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  analysis_error! {
    name:   circular_variable_dependency,
    input:  "a := b\nb := a",
    offset: 0,
    line:   0,
    column: 0,
    width:  1,
    kind:   CircularVariableDependency { variable: "a".into(), circle: vec!["a".into(), "b".into(), "a".into()] },
  }

  analysis_error! {
    name:   self_variable_dependency,
    input:  "a := a",
    offset: 0,
    line:   0,
    column: 0,
    width:  1,
    kind:   CircularVariableDependency { variable: "a".into(), circle: vec!["a".into(), "a".into()] },
  }

  analysis_error! {
    name:   circular_function_variable_dependency,
    input:  "a := f()\nf() := a",
    offset: 0,
    line:   0,
    column: 0,
    width:  1,
    kind:   CircularVariableDependency { variable: "a".into(), circle: vec!["a".into(), "a".into()] },
  }

  analysis_error! {
    name:   circular_transitive_function_variable_dependency,
    input:  "a := f()\nf() := g()\ng() := a",
    offset: 0,
    line:   0,
    column: 0,
    width:  1,
    kind:   CircularVariableDependency { variable: "a".into(), circle: vec!["a".into(), "a".into()] },
  }

  analysis_error! {
    name:   constant_shadowing_self_variable_dependency,
    input:  "HEX := HEX",
    offset: 0,
    line:   0,
    column: 0,
    width:  3,
    kind:   CircularVariableDependency { variable: "HEX".into(), circle: vec!["HEX".into(), "HEX".into()] },
  }

  analysis_error! {
    name:   constant_shadowing_circular_variable_dependency,
    input:  "x := HEX\nHEX := x",
    offset: 9,
    line:   1,
    column: 0,
    width:  3,
    kind:   CircularVariableDependency { variable: "HEX".into(), circle: vec!["HEX".into(), "x".into(), "HEX".into()] },
  }

  #[test]
  fn function_parameters_shadow_variables() {
    testing::compile("a := f('x')\nf(a) := a");
  }

  analysis_error! {
    name:   unknown_expression_variable,
    input:  "x := yy",
    offset: 5,
    line:   0,
    column: 5,
    width:  2,
    kind:   UndefinedVariable { variable: "yy".into() },
  }

  analysis_error! {
    name:   undefined_function_parameter,
    input:  "x := env_var(yy)",
    offset: 13,
    line:   0,
    column: 13,
    width:  2,
    kind:   UndefinedVariable { variable: "yy".into() },
  }

  analysis_error! {
    name:   undefined_function_parameter_binary_first,
    input:  "x := env_var_or_default(yy, 'foo')",
    offset: 24,
    line:   0,
    column: 24,
    width:  2,
    kind:   UndefinedVariable { variable: "yy".into() },
  }

  analysis_error! {
    name:   undefined_function_parameter_binary_second,
    input:  "x := env_var_or_default('foo', yy)",
    offset: 31,
    line:   0,
    column: 31,
    width:  2,
    kind:   UndefinedVariable { variable: "yy".into() },
  }
}
