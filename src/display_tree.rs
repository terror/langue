use super::*;

pub struct DisplayTree<'a> {
  pub(crate) language: &'a Language,
  pub(crate) parse: &'a Parse,
}

impl Display for DisplayTree<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let mut depth = 0;

    for event in self.parse.syntax().preorder_with_tokens() {
      match event {
        WalkEvent::Enter(element) => {
          let range = element.text_range();

          write!(
            f,
            "{:indent$}{}@{}..{}",
            "",
            self.language.name(element.kind()),
            u32::from(range.start()),
            u32::from(range.end()),
            indent = depth * 2,
          )?;

          if let NodeOrToken::Token(token) = element {
            write!(f, " {:?}", token.text())?;
          }

          writeln!(f)?;

          depth += 1;
        }
        WalkEvent::Leave(_) => depth -= 1,
      }
    }

    for error in &self.parse.errors {
      writeln!(
        f,
        "error@{}..{}: {}",
        error.range.start, error.range.end, error.message
      )?;
    }

    Ok(())
  }
}
