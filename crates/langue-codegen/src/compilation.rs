use super::*;

pub(crate) type CompileResult<T> = Result<T, Vec<Diagnostic>>;

pub(crate) struct Compilation<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
  pub(crate) language: &'a Language,
  pub(crate) languages: &'src [(String, String)],
  pub(crate) messages: Option<&'src str>,
  pub(crate) source: &'src str,
}

impl<'src> Compilation<'_, 'src> {
  pub(crate) fn embedded(&self) -> Vec<(&'src str, &'src str)> {
    let mut embedded = Vec::<(&str, &str)>::new();

    let sources = iter::once(self.source)
      .chain(self.languages.iter().map(|(_, text)| text.as_str()));

    for source in sources {
      let Ok(grammar) = Parser::parse(source) else {
        continue;
      };

      for declaration in grammar.languages {
        let name = declaration.name.text;

        let path = declaration.path.unescape();

        let Some((_, text)) =
          self.languages.iter().find(|(other, _)| *other == path)
        else {
          continue;
        };

        if name == self.name()
          || embedded.iter().any(|(other, _)| *other == name)
        {
          continue;
        }

        embedded.push((name, text));
      }
    }

    embedded
  }

  pub(crate) fn name(&self) -> &str {
    self.context.grammar().name.text
  }

  pub(crate) fn package_name(&self) -> String {
    Self::sanitize(self.name())
  }

  pub(crate) fn run<T>(
    source: &str,
    messages: Option<&str>,
    languages: &[(String, String)],
    f: impl FnOnce(&Compilation) -> CompileResult<T>,
  ) -> CompileResult<T> {
    let grammar = Parser::parse(source)?;

    let context = Context::new(&grammar);

    let language = Language::new(&context)?;

    f(&Compilation {
      context: &context,
      language: &language,
      languages,
      messages,
      source,
    })
  }

  fn sanitize(name: &str) -> String {
    let name = name
      .chars()
      .map(|character| {
        if character.is_ascii_alphanumeric() {
          character.to_ascii_lowercase()
        } else {
          '-'
        }
      })
      .collect::<String>();

    let name = name.trim_start_matches('-');

    if name.is_empty() {
      return "language".into();
    }

    name.into()
  }

  pub(crate) fn sources(&self, directory: &str) -> Vec<Artifact> {
    let name = self.name();

    iter::once(Artifact::new(
      &format!("{directory}{name}.langue"),
      self.source,
    ))
    .chain(self.messages.map(|messages| {
      Artifact::new(&format!("{directory}{name}.messages"), messages)
    }))
    .chain(
      self
        .languages
        .iter()
        .map(|(path, text)| Artifact::new(&format!("{directory}{path}"), text)),
    )
    .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sanitize() {
    #[track_caller]
    fn case(name: &str, expected: &str) {
      assert_eq!(Compilation::sanitize(name), expected);
    }

    case("foo", "foo");
    case("FooBar", "foobar");
    case("foo_bar", "foo-bar");
    case("_foo", "foo");
    case("_", "language");
  }
}
