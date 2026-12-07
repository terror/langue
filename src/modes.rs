use super::*;

pub(crate) const DEFAULT_MODE: &str = "default";

#[derive(Debug, Default)]
pub(crate) struct Modes {
  pub(crate) actions: HashMap<SyntaxKind, Action>,
  pub(crate) active: HashMap<SyntaxKind, Vec<usize>>,
}

impl Modes {
  pub(crate) fn action(&self, kind: SyntaxKind) -> Option<Action> {
    self.actions.get(&kind).copied()
  }

  pub(crate) fn active(&self, kind: SyntaxKind, mode: usize) -> bool {
    self
      .active
      .get(&kind)
      .map_or(mode == 0, |modes| modes.contains(&mode))
  }
}
