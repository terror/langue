#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GbnfNode {
  Choice(Vec<Self>),
  Empty,
  Immediate(usize),
  Never,
  Repetition {
    node: Box<Self>,
    operator: &'static str,
  },
  Rule(usize),
  Sequence(Vec<Self>),
  Terminal(usize),
}
