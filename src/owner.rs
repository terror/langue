#[derive(Clone, Copy)]
pub(crate) enum Owner {
  Grammar(usize),
  Input(usize),
}
