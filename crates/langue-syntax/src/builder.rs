use super::*;

#[derive(Default)]
pub(crate) struct Builder {
  children: Vec<usize>,
  green: GreenNodeBuilder<'static>,
  parents: Vec<usize>,
  silent: bool,
}

impl Builder {
  pub(crate) fn checkpoint(&self) -> Checkpoint {
    Checkpoint {
      children: self.children.len(),
      green: self.green.checkpoint(),
    }
  }

  pub(crate) fn depth(&self, checkpoint: Option<Checkpoint>) -> usize {
    let wrapped = checkpoint.map_or(0, |checkpoint| {
      self.children[checkpoint.children..]
        .iter()
        .copied()
        .max()
        .unwrap_or(0)
    });

    self.parents.len() + 1 + wrapped
  }

  pub(crate) fn finish(self) -> GreenNode {
    self.green.finish()
  }

  pub(crate) fn finish_node(&mut self) {
    if let Some(start) = self.parents.pop() {
      let height = self.children[start..].iter().copied().max().unwrap_or(0);
      self.children.truncate(start);
      self.children.push(height + 1);
    }

    if !self.silent {
      self.green.finish_node();
    }
  }

  pub(crate) fn fork(&self) -> Self {
    Self {
      children: self.children.clone(),
      parents: self.parents.clone(),
      ..Self::silent()
    }
  }

  pub(crate) fn silent() -> Self {
    Self {
      silent: true,
      ..Self::default()
    }
  }

  pub(crate) fn start_node(&mut self, kind: SyntaxKind) {
    self.parents.push(self.children.len());

    if !self.silent {
      self.green.start_node(kind.into());
    }
  }

  pub(crate) fn start_node_at(
    &mut self,
    checkpoint: Checkpoint,
    kind: SyntaxKind,
  ) {
    self.parents.push(checkpoint.children);

    if !self.silent {
      self.green.start_node_at(checkpoint.green, kind.into());
    }
  }

  pub(crate) fn token(&mut self, kind: SyntaxKind, text: &str) {
    self.children.push(0);

    if !self.silent {
      self.green.token(kind.into(), text);
    }
  }
}
