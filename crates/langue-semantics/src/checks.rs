use super::*;

type Check = Box<dyn Fn(&SyntaxNode, &mut CheckContext) + Send + Sync>;

#[derive(Default)]
pub struct Checks {
  checks: Vec<Check>,
}

impl Checks {
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  #[must_use]
  pub fn on<N: AstNode + 'static>(
    mut self,
    check: impl Fn(&N, &mut CheckContext) + Send + Sync + 'static,
  ) -> Self {
    self.checks.push(Box::new(move |node, context| {
      if let Some(node) = N::cast(node.clone()) {
        check(&node, context);
      }
    }));

    self
  }
}

impl Hooks for Checks {
  fn validate(&self, semantics: &Semantics, diagnostics: &mut Vec<Diagnostic>) {
    let mut context = CheckContext {
      diagnostics: Vec::new(),
      semantics,
    };

    for node in semantics.root().descendants() {
      for check in &self.checks {
        check(&node, &mut context);
      }
    }

    diagnostics.extend(context.diagnostics);
  }
}
