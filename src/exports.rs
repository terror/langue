use super::*;

#[derive(Debug, Default)]
pub(crate) struct Exports(HashMap<String, Vec<Symbol>>);

impl Exports {
  pub(crate) fn new<'a>(
    language: &Language,
    documents: impl Iterator<Item = (&'a lsp_types::Url, &'a Document)>,
  ) -> Self {
    let mut exports = Self::default();

    for (uri, document) in documents {
      for definition in document.index().exports(language) {
        exports
          .0
          .entry(definition.name.clone())
          .or_default()
          .push(document.symbol_of(definition, uri));
      }
    }

    exports
  }

  pub(crate) fn resolve(
    &self,
    uri: &lsp_types::Url,
    reference: &Reference,
  ) -> Option<&Symbol> {
    self.0.get(&reference.name)?.iter().find(|export| {
      export.location.uri != *uri && reference.kinds.contains(&export.kind)
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn resolve() {
    #[track_caller]
    fn case(uri: &str, kind: usize, expected: bool) {
      let foo = "file:///foo".parse::<lsp_types::Url>().unwrap();

      let exports = Exports(HashMap::from([(
        "a".into(),
        vec![Symbol {
          kind: 0,
          location: lsp_types::Location::new(foo, lsp_types::Range::default()),
          token: SyntaxKind::ROOT,
        }],
      )]));

      let reference = Reference {
        builtin: None,
        kinds: vec![kind],
        name: "a".into(),
        range: 0..1,
        resolved: None,
        scope: 0,
      };

      assert_eq!(
        exports.resolve(&uri.parse().unwrap(), &reference).is_some(),
        expected,
      );
    }

    case("file:///bar", 0, true);
    case("file:///foo", 0, false);
    case("file:///bar", 1, false);
  }
}
