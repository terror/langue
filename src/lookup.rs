#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lookup {
  Lexical,
  Member { qualifier: usize },
  Opaque,
}
