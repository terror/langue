use super::*;

#[derive(Clone, Copy)]
pub enum Task<'a> {
  Bind {
    binding: &'a Binding,
    start: usize,
  },
  Finish,
  Iteration {
    repetition: &'a Repetition,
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
}
