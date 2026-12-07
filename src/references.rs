use super::*;

pub(crate) struct References<'a> {
  stack: Vec<&'a Expression>,
}

impl<'a> References<'a> {
  pub(crate) fn new(root: &'a Expression) -> Self {
    Self { stack: vec![root] }
  }
}

impl<'a> Iterator for References<'a> {
  type Item = Reference<'a>;

  fn next(&mut self) -> Option<Self::Item> {
    loop {
      match self.stack.pop()? {
        Expression::And { lhs, rhs }
        | Expression::Comparison { lhs, rhs, .. }
        | Expression::Concatenation { lhs, rhs, .. }
        | Expression::ListConcatenation { lhs, rhs, .. }
        | Expression::Or { lhs, rhs } => {
          self.stack.push(rhs);
          self.stack.push(lhs);
        }
        Expression::Assert {
          condition, message, ..
        } => {
          if let Some(message) = message {
            self.stack.push(message);
          }
          self.stack.push(condition);
        }
        Expression::Backtick { .. } | Expression::StringLiteral { .. } => {}
        Expression::Call { name, arguments } => {
          for arg in arguments.iter().rev() {
            self.stack.push(arg);
          }
          return Some(Reference::Call {
            name,
            arguments: arguments.len(),
          });
        }
        Expression::Conditional {
          condition,
          then,
          otherwise,
        } => {
          if let Some(otherwise) = otherwise {
            self.stack.push(otherwise);
          }
          self.stack.push(then);
          self.stack.push(condition);
        }
        Expression::FormatString { expressions, .. } => {
          for (expression, _string) in expressions.iter().rev() {
            self.stack.push(expression);
          }
        }
        Expression::Group { contents } => {
          self.stack.push(contents);
        }
        Expression::Join { lhs, rhs, .. } => {
          self.stack.push(rhs);
          if let Some(lhs) = lhs {
            self.stack.push(lhs);
          }
        }
        Expression::List { elements, .. } => {
          for element in elements.iter().rev() {
            self.stack.push(element);
          }
        }
        Expression::Not { operand } => {
          self.stack.push(operand);
        }
        Expression::Variable { name, .. } => return Some(Reference::Variable(name)),
      }
    }
  }
}
