#[derive(Clone, Copy)]
pub struct Checkpoint {
  pub(crate) children: usize,
  pub(crate) green: rowan::Checkpoint,
}
