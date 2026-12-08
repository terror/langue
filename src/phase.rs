#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Phase {
  Exited,
  Initialized,
  ShutDown,
  Uninitialized,
}
