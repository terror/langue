#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
  Pop,
  Push(usize),
}
