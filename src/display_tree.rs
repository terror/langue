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

            let kinds = |kinds: &[usize]| {
              kinds
                .iter()
                .map(|kind| self.language.kinds[*kind].name.as_str())
                .collect::<Vec<&str>>()
                .join(" | ")
            };

            match self.parse.bindings.get(&usize::from(range.start())) {
              Some(Binding::Definition { kind, .. }) => {
                write!(f, " [def {}]", kinds(slice::from_ref(kind)))?;
              }
              Some(Binding::Reference { kinds: references }) => {
                write!(f, " [ref {}]", kinds(references))?;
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
