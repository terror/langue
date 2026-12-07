use super::*;

#[derive(Debug, Default)]
pub(crate) struct Exports {
  imports: Option<HashMap<lsp_types::Url, HashSet<lsp_types::Url>>>,
  symbols: HashMap<String, Vec<Symbol>>,
}

impl Exports {
  fn imported(&self, uri: &lsp_types::Url, target: &lsp_types::Url) -> bool {
    let Some(imports) = &self.imports else {
      return true;
    };

    imports
      .get(uri)
      .is_some_and(|imports| imports.contains(target))
  }

  pub(crate) fn new<'a>(
    language: &Language,
    documents: impl Iterator<Item = (&'a lsp_types::Url, &'a Document)>,
  ) -> Self {
    let mut exports = Self {
      imports: language.imports.then(HashMap::new),
      symbols: HashMap::new(),
    };

    for (uri, document) in documents {
      if let Some(imports) = &mut exports.imports {
        imports.insert(uri.clone(), document.imports(uri));
      }

      for definition in document.index().exports(language) {
        exports
          .symbols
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
    self.symbols.get(&reference.name)?.iter().find(|symbol| {
      symbol.location.uri != *uri
        && reference.kinds.contains(&symbol.kind)
        && self.imported(uri, &symbol.location.uri)
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn resolve() {
    #[track_caller]
    fn case(uri: &str, kind: usize, imports: Option<&[&str]>, expected: bool) {
      let foo = "file:///foo".parse::<lsp_types::Url>().unwrap();

      let exports = Exports {
        imports: imports.map(|imports| {
          HashMap::from([(
            "file:///bar".parse().unwrap(),
            imports
              .iter()
              .map(|import| import.parse().unwrap())
              .collect(),
          )])
        }),
        symbols: HashMap::from([(
          "a".into(),
          vec![Symbol {
            kind: 0,
            location: lsp_types::Location::new(
              foo,
              lsp_types::Range::default(),
            ),
            token: SyntaxKind::ROOT,
          }],
        )]),
      };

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

    case("file:///bar", 0, None, true);
    case("file:///foo", 0, None, false);
    case("file:///bar", 1, None, false);
    case("file:///bar", 0, Some(&["file:///foo"]), true);
    case("file:///bar", 0, Some(&["file:///baz"]), false);
    case("file:///baz", 0, Some(&["file:///foo"]), false);
  }
}
