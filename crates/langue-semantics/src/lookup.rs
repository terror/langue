#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lookup {
  Lexical,
  Member { qualifier: usize },
  Opaque,
}
