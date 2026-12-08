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

            let binding = if token.text().is_empty() {
              None
            } else {
              self.parse.binding(usize::from(range.start()))
            };

            match binding {
              Some(Binding::Definition { kind, .. }) => {
                write!(
                  f,
                  " [def {}]",
                  self.language.kind_names(slice::from_ref(kind), " | ")
                )?;
              }
              Some(Binding::Import) => write!(f, " [import]")?,
              Some(Binding::Reference { kinds, .. }) => {
                write!(f, " [ref {}]", self.language.kind_names(kinds, " | "))?;
              }
              None => {}
            }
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
