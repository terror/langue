#[derive(Clone, Copy)]
pub(crate) struct Checkpoint {
  pub(crate) children: usize,
  pub(crate) green: rowan::Checkpoint,
}
