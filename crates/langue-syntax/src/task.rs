use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Task<'a> {
  Bind {
    binding: &'a Binding,
    start: usize,
  },
  Finish,
  Iteration {
    repetition: &'a Repetition,
    start: usize,
  },
  Label {
    name: &'a str,
    start: usize,
  },
  Operand {
    min: u64,
    production: &'a Production,
  },
  Operators {
    checkpoint: Checkpoint,
    min: u64,
    production: &'a Production,
  },
  Repetition(&'a Repetition),
  Return,
  Term(&'a Term),
  Type {
    start: usize,
  },
}
