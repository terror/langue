use super::*;

#[derive(Clone, Debug)]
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

  pub(crate) fn insert(
    &mut self,
    language: &Language,
    uri: &lsp_types::Url,
    document: &Document,
  ) {
    if let Some(imports) = &mut self.imports {
      imports.insert(uri.clone(), document.imports(uri));
    }

    for definition in document.index().exports(language) {
      let symbols = self.symbols.entry(definition.name.clone()).or_default();

      let position =
        symbols.partition_point(|symbol| symbol.location.uri <= *uri);

      symbols.insert(position, document.symbol_of(definition, uri));
    }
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
      exports.insert(language, uri, document);
    }

    exports
  }

  pub(crate) fn remove(
    &mut self,
    uri: &lsp_types::Url,
    names: &BTreeSet<(String, usize)>,
  ) {
    if let Some(imports) = &mut self.imports {
      imports.remove(uri);
    }

    for (name, _) in names {
      let Some(symbols) = self.symbols.get_mut(name) else {
        continue;
      };

      symbols.retain(|symbol| symbol.location.uri != *uri);

      if symbols.is_empty() {
        self.symbols.remove(name);
      }
    }
  }

  pub(crate) fn resolve(
    &self,
    uri: &lsp_types::Url,
    reference: &Reference,
  ) -> Option<&Symbol> {
    if reference.lookup != Lookup::Lexical {
      return None;
    }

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
  fn insert_and_remove() {
    fn uris(exports: &Exports) -> Vec<&str> {
      exports
        .symbols
        .values()
        .flatten()
        .map(|symbol| symbol.location.uri.as_str())
        .collect()
    }

    let language = r"
      grammar foo;
      kind bar: hoisted @export;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Defs = Def*;
      Def = 'def' name @def(bar);
    "
    .parse::<Language>()
    .unwrap();

    let bar = "file:///bar".parse::<lsp_types::Url>().unwrap();

    let baz = "file:///baz".parse::<lsp_types::Url>().unwrap();

    let document = Document::new(&language, "def a");

    let names = document.exports(&language);

    let mut exports = Exports::new(&language, iter::once((&baz, &document)));

    exports.insert(&language, &bar, &document);

    assert_eq!(uris(&exports), ["file:///bar", "file:///baz"]);

    exports.remove(&bar, &names);

    assert_eq!(uris(&exports), ["file:///baz"]);

    exports.remove(&baz, &names);

    assert_eq!(exports.symbols.len(), 0);
  }

  #[test]
  fn resolve() {
    #[track_caller]
    fn case(
      uri: &str,
      kind: usize,
      lookup: Lookup,
      imports: Option<&[&str]>,
      expected: bool,
    ) {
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
        lookup,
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

    case("file:///bar", 0, Lookup::Lexical, None, true);
    case("file:///foo", 0, Lookup::Lexical, None, false);
    case("file:///bar", 1, Lookup::Lexical, None, false);
    case(
      "file:///bar",
      0,
      Lookup::Lexical,
      Some(&["file:///foo"]),
      true,
    );
    case(
      "file:///bar",
      0,
      Lookup::Lexical,
      Some(&["file:///baz"]),
      false,
    );
    case(
      "file:///baz",
      0,
      Lookup::Lexical,
      Some(&["file:///foo"]),
      false,
    );
    case(
      "file:///bar",
      0,
      Lookup::Member { qualifier: 0 },
      None,
      false,
    );
  }
}
