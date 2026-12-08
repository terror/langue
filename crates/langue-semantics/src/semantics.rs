use super::*;

#[derive(Debug)]
pub struct Semantics<'a> {
  pub(crate) definitions: Vec<SyntaxToken>,
  pub(crate) index: Cow<'a, Index>,
  pub(crate) language: &'a Language,
  parse: &'a Parse,
  pub(crate) references: Vec<SyntaxToken>,
  pub(crate) root: SyntaxNode,
}

impl<'a> Semantics<'a> {
  #[must_use]
  pub fn conflicts(&self, edits: &[Edit]) -> Vec<Diagnostic> {
    let mut text = self.root.to_string();

    for edit in edits.iter().rev() {
      edit.apply(&mut text);
    }

    let parse = self.language.parse(&text);

    let after = Index::new(self.language, &parse);

    let duplicates = self
      .index
      .definitions
      .iter()
      .enumerate()
      .filter(|(id, _)| !self.index.duplicated(*id))
      .filter_map(|(_, definition)| {
        let start = Self::shift(edits, definition.range.start)?;

        let id = after
          .definitions
          .binary_search_by_key(&start, |definition| definition.range.start)
          .ok()?;

        after.duplicated(id).then(|| {
          Diagnostic::new(
            format!("`{}` would be defined twice", after.definitions[id].name),
            definition.range.clone(),
          )
        })
      });

    let changed = self.index.references.iter().filter_map(|reference| {
      let start = Self::shift(edits, reference.range.start)?;

      let id = after.reference_starting_at(start)?;

      let expected = match reference.resolved {
        Some(definition) => Some(Self::shift(
          edits,
          self.index.definitions[definition].range.start,
        )?),
        None => None,
      };

      let actual = after.references[id]
        .resolved
        .map(|definition| after.definitions[definition].range.start);

      (expected != actual).then(|| {
        Diagnostic::new(
          format!(
            "`{}` would refer to a different definition",
            after.references[id].name,
          ),
          reference.range.clone(),
        )
      })
    });

    let mut diagnostics =
      duplicates.chain(changed).collect::<Vec<Diagnostic>>();

    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);

    diagnostics
  }

  #[must_use]
  pub fn definition(&self, token: &SyntaxToken) -> Option<Definition<'_>> {
    let id = self
      .index
      .definitions
      .binary_search_by_key(&Self::start(token), |definition| {
        definition.range.start
      })
      .ok()?;

    Some(Definition {
      id,
      semantics: self,
    })
  }

  pub fn definitions(&self) -> impl Iterator<Item = Definition<'_>> {
    (0..self.index.definitions.len()).map(|id| Definition {
      id,
      semantics: self,
    })
  }

  #[must_use]
  pub fn diagnostics(&self) -> Vec<Diagnostic> {
    self
      .parse
      .errors
      .iter()
      .cloned()
      .chain(self.index.diagnostics(self.language, self.parse, |_| false))
      .collect()
  }

  #[must_use]
  pub fn from_index(
    language: &'a Language,
    parse: &'a Parse,
    index: &'a Index,
  ) -> Self {
    Self::with_index(language, parse, Cow::Borrowed(index))
  }

  pub(crate) fn index(
    language: &'a Language,
    parse: &'a Parse,
    mut visit: impl FnMut(&SyntaxToken),
  ) -> Self {
    let mut definitions = Vec::new();

    let mut references = Vec::new();

    let index = Indexer::index(language, parse, |token| {
      match parse.binding(Self::start(token)) {
        Some(Binding::Definition { .. }) => definitions.push(token.clone()),
        Some(Binding::Reference { .. }) => references.push(token.clone()),
        Some(Binding::Import) | None => {}
      }

      visit(token);
    });

    Self {
      definitions,
      index: Cow::Owned(index),
      language,
      parse,
      references,
      root: parse.syntax(),
    }
  }

  #[must_use]
  pub fn new(language: &'a Language, parse: &'a Parse) -> Self {
    Self::index(language, parse, |_| {})
  }

  #[must_use]
  pub fn resolve(&self, token: &SyntaxToken) -> Option<Resolution<'_>> {
    let reference = &self.index.references
      [self.index.reference_starting_at(Self::start(token))?];

    if let Some(id) = reference.resolved {
      return Some(Resolution::Definition(Definition {
        id,
        semantics: self,
      }));
    }

    if let Some(kind) = reference.builtin {
      return Some(Resolution::Builtin {
        kind: &self.language.kinds[kind].name,
      });
    }

    if self.index.checked(reference) {
      Some(Resolution::Unresolved)
    } else {
      Some(Resolution::Opaque)
    }
  }

  #[must_use]
  pub fn root(&self) -> SyntaxNode {
    self.root.clone()
  }

  fn shift(edits: &[Edit], offset: usize) -> Option<usize> {
    let mut added = 0;

    let mut removed = 0;

    for edit in edits {
      if edit.range.start == offset && !edit.range.is_empty() {
        break;
      }

      if edit.range.start > offset {
        break;
      }

      if edit.range.end > offset {
        return None;
      }

      added += edit.text.len();

      removed += edit.range.len();
    }

    Some(offset + added - removed)
  }

  fn start(token: &SyntaxToken) -> usize {
    token.text_range().start().into()
  }

  fn with_index(
    language: &'a Language,
    parse: &'a Parse,
    index: Cow<'a, Index>,
  ) -> Self {
    let root = parse.syntax();

    let mut definitions = Vec::new();

    let mut references = Vec::new();

    for token in root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      match parse.binding(Self::start(&token)) {
        Some(Binding::Definition { .. }) => definitions.push(token),
        Some(Binding::Reference { .. }) => references.push(token),
        Some(Binding::Import) | None => {}
      }
    }

    Self {
      definitions,
      index,
      language,
      parse,
      references,
      root,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  const GRAMMAR: &str = r"
    grammar foo;
    kind function: hoisted @builtin(print);
    kind variable: sequential;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Function | Let | Use;
    Function @scope = 'fn' name @def(function, members) '{' Item* '}';
    Let = 'let' name @def(variable) ';';
    Use = 'use' Expr ';';
    Expr =
      | Member: Expr '.' name @ref(function | variable, member) @prec(1, postfix)
      | Call: Expr '(' ')' @prec(1, postfix)
      | Name: name @ref(function | variable);
  ";

  const TEXT: &str = "fn a { let b; } use a.b; use c; use print; use a().b;";

  fn token(semantics: &Semantics, offset: u32) -> SyntaxToken {
    semantics
      .root()
      .token_at_offset(offset.into())
      .right_biased()
      .unwrap()
  }

  #[test]
  fn conflicts() {
    #[track_caller]
    fn case(edits: &[(Range<usize>, &str)], expected: &[Diagnostic]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let parse = language.parse(TEXT);

      let edits = edits
        .iter()
        .map(|(range, text)| Edit {
          range: range.clone(),
          text: (*text).into(),
        })
        .collect::<Vec<Edit>>();

      assert_eq!(
        Semantics::new(&language, &parse).conflicts(&edits),
        expected
      );
    }

    case(&[(11..12, "d"), (22..23, "d"), (51..52, "d")], &[]);
    case(
      &[(3..4, "c"), (20..21, "c"), (47..48, "c")],
      &[Diagnostic::new(
        "`c` would refer to a different definition",
        29..30,
      )],
    );
  }

  #[test]
  fn definition() {
    let language = GRAMMAR.parse::<Language>().unwrap();

    let parse = language.parse(TEXT);

    let semantics = Semantics::new(&language, &parse);

    let definition = semantics.definition(&token(&semantics, 3)).unwrap();

    assert_eq!(
      (
        definition.kind(),
        definition.name(),
        definition.range(),
        language.name(definition.node().kind()),
        definition.token().text().to_owned(),
        definition
          .references()
          .map(|token| Range::<usize>::from(token.text_range()))
          .collect::<Vec<Range<usize>>>(),
      ),
      (
        "function",
        "a",
        3..4,
        "Function",
        "a".into(),
        vec![20..21, 47..48]
      ),
    );

    assert_eq!(
      semantics
        .definitions()
        .map(Definition::name)
        .collect::<Vec<&str>>(),
      ["a", "b"],
    );

    assert_eq!(semantics.definition(&token(&semantics, 0)), None);
  }

  #[test]
  fn resolve() {
    #[track_caller]
    fn case(semantics: &Semantics, offset: u32, expected: Option<Resolution>) {
      assert_eq!(semantics.resolve(&token(semantics, offset)), expected);
    }

    let language = GRAMMAR.parse::<Language>().unwrap();

    let parse = language.parse(TEXT);

    let semantics = Semantics::new(&language, &parse);

    let definition = |offset| {
      Some(Resolution::Definition(
        semantics.definition(&token(&semantics, offset)).unwrap(),
      ))
    };

    case(&semantics, 0, None);
    case(&semantics, 20, definition(3));
    case(&semantics, 22, definition(11));
    case(&semantics, 29, Some(Resolution::Unresolved));
    case(
      &semantics,
      36,
      Some(Resolution::Builtin { kind: "function" }),
    );
    case(&semantics, 51, Some(Resolution::Opaque));
  }
}
