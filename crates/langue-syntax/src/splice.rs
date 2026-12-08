use super::*;

pub trait Splice {
  fn splice(&self) -> String;
}

impl Splice for str {
  fn splice(&self) -> String {
    self.to_owned()
  }
}

impl Splice for String {
  fn splice(&self) -> String {
    self.clone()
  }
}

impl Splice for SyntaxNode {
  fn splice(&self) -> String {
    self.to_string()
  }
}

impl Splice for SyntaxToken {
  fn splice(&self) -> String {
    self.text().to_owned()
  }
}

impl<T: Splice + ?Sized> Splice for &T {
  fn splice(&self) -> String {
    (**self).splice()
  }
}
