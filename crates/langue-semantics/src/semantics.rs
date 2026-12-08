use super::*;

#[derive(Debug)]
pub struct Semantics<'a> {
  bound: OnceCell<BoundTokens>,
  pub(crate) index: Cow<'a, Index>,
  pub(crate) language: &'a Language,
  parse: &'a Parse,
  pub(crate) root: SyntaxNode,
}

impl<'a> Semantics<'a> {
  pub(crate) fn bound(&self) -> &BoundTokens {
    self.bound.get_or_init(|| {
      let mut bound = BoundTokens::default();

      for token in self
        .root
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
      {
        bound.push(self.parse, &token);
      }

      bound
    })
  }

  #[must_use]
  pub fn conflicts(&self, edits: &[Edit]) -> Vec<Diagnostic> {
    let after = self.reindex(edits);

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

  fn copied(&self, edits: &[Edit], value: Range<usize>) -> bool {
    let after = self.reindex(edits);

    let originals = self
      .index
      .references
      .iter()
      .filter(|reference| value.contains(&reference.range.start))
      .collect::<Vec<&Reference>>();

    let mut delta = 0;

    for edit in edits {
      let start = edit.range.start.saturating_add_signed(delta);

      delta += edit.text.len().cast_signed() - edit.range.len().cast_signed();

      if edit.text.is_empty() {
        continue;
      }

      let output = start..start + edit.text.len();

      let copies = after
        .references
        .iter()
        .filter(|reference| output.contains(&reference.range.start))
        .collect::<Vec<&Reference>>();

      if copies.len() != originals.len() {
        return false;
      }

      for (original, copy) in originals.iter().zip(copies) {
        let expected = match original.resolved {
          Some(definition) => {
            let Some(start) = Self::shift(
              edits,
              self.index.definitions[definition].range.start,
            ) else {
              return false;
            };

            Some(start)
          }
          None => None,
        };

        let actual = copy
          .resolved
          .map(|definition| after.definitions[definition].range.start);

        if expected != actual {
          return false;
        }
      }
    }

    true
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
  pub fn extract(&self, range: Range<usize>, name: &str) -> Option<Vec<Edit>> {
    let value = self.selected(range)?;

    let anchors = value
      .ancestors()
      .skip(1)
      .filter(|anchor| anchor.parent().is_some())
      .collect::<Vec<SyntaxNode>>();

    let mut shapes = HashSet::new();

    let language = self.language;

    let mut templates = self
      .definitions()
      .filter_map(|definition| Template::new(language, definition))
      .collect::<Vec<Template>>();

    templates.sort_by_key(Template::len);

    let templates = templates
      .into_iter()
      .chain(iter::once_with(|| Self::sampled(language)).flatten())
      .filter(|template| shapes.insert(template.shape()));

    for template in templates {
      let mut starts = HashSet::new();

      for anchor in &anchors {
        if !starts.insert(anchor.text_range().start()) {
          continue;
        }

        if let Some(edits) = self.extraction(&template, anchor, &value, name) {
          return Some(edits);
        }
      }
    }

    None
  }

  fn extraction(
    &self,
    template: &Template,
    anchor: &SyntaxNode,
    value: &SyntaxNode,
    name: &str,
  ) -> Option<Vec<Edit>> {
    let (definition, offset) =
      template.instantiate(name, &SyntaxEditor::dedent(self.language, value));

    let insertion = usize::from(anchor.text_range().start());

    let text = self.root.to_string();

    let line = text[..insertion].rfind('\n').map_or(0, |index| index + 1);

    let indentation = &text[line..insertion];

    let separator = if !indentation.chars().all(char::is_whitespace) {
      " ".into()
    } else if definition.ends_with('\n') {
      indentation.to_owned()
    } else {
      format!("\n{indentation}")
    };

    let mut editor = SyntaxEditor::new(self.root.clone());

    editor.insert_before(anchor.clone(), format!("{definition}{separator}"));

    editor.replace(value.clone(), name);

    let edits = editor.finish(self.language)?;

    let range = Range::<usize>::from(value.text_range());

    if self
      .conflicts(&edits)
      .iter()
      .any(|conflict| !range.contains(&conflict.range.start))
    {
      return None;
    }

    let after = self.reindex(&edits);

    let defined = after
      .definitions
      .binary_search_by_key(&(insertion + template.name()), |definition| {
        definition.range.start
      })
      .ok()?;

    if after.duplicated(defined) {
      return None;
    }

    let reference =
      after.reference_starting_at(Self::shift(&edits, range.start)?)?;

    if after.references[reference].resolved != Some(defined)
      || Self::unresolved(&after) > Self::unresolved(&self.index)
    {
      return None;
    }

    let moved = |position: usize| {
      if range.contains(&position) {
        Some(insertion + offset + position - range.start)
      } else {
        Self::shift(&edits, position)
      }
    };

    self
      .index
      .references
      .iter()
      .filter(|reference| range.contains(&reference.range.start))
      .all(|original| {
        let Some(copy) = moved(original.range.start)
          .and_then(|start| after.reference_starting_at(start))
        else {
          return false;
        };

        let expected = original.resolved.map(|definition| {
          moved(self.index.definitions[definition].range.start)
        });

        let actual = after.references[copy]
          .resolved
          .map(|definition| Some(after.definitions[definition].range.start));

        expected == actual
      })
      .then_some(edits)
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
    let mut bound = BoundTokens::default();

    let index = Indexer::index(language, parse, |token| {
      bound.push(parse, token);
      visit(token);
    });

    Self {
      bound: OnceCell::from(bound),
      index: Cow::Owned(index),
      language,
      parse,
      root: parse.syntax(),
    }
  }

  #[must_use]
  pub fn inline(&self, token: &SyntaxToken) -> Option<Vec<Edit>> {
    let definition = match self.resolve(token) {
      Some(Resolution::Definition(definition)) => definition,
      _ => self.definition(token)?,
    };

    if definition.data().exported(self.language) {
      return None;
    }

    let node = definition.node();

    let end = definition.token().text_range().end();

    let value = node
      .children()
      .filter(|child| child.text_range().start() >= end)
      .last()?;

    let mut editor = SyntaxEditor::new(self.root.clone());

    editor.delete(node.clone());

    for reference in definition.references() {
      let parent = reference.parent()?;

      if parent.text_range() != reference.text_range()
        || node.text_range().contains_range(reference.text_range())
      {
        return None;
      }

      editor.replace(parent, SyntaxEditor::dedent(self.language, &value));
    }

    let edits = editor.finish(self.language)?;

    if !self.conflicts(&edits).is_empty() {
      return None;
    }

    self
      .copied(&edits, value.text_range().into())
      .then_some(edits)
  }

  #[must_use]
  pub fn new(language: &'a Language, parse: &'a Parse) -> Self {
    Self::index(language, parse, |_| {})
  }

  fn reindex(&self, edits: &[Edit]) -> Index {
    let mut text = self.root.to_string();

    for edit in edits.iter().rev() {
      edit.apply(&mut text);
    }

    Index::new(self.language, &self.language.parse(&text))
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

  fn sampled(language: &Language) -> Vec<Template> {
    let mut templates = language
      .samples()
      .iter()
      .flat_map(|sample| {
        let parse = language.parse(sample);

        Semantics::new(language, &parse)
          .definitions()
          .filter_map(|definition| Template::new(language, definition))
          .collect::<Vec<Template>>()
      })
      .collect::<Vec<Template>>();

    templates.sort_by_key(Template::len);

    templates
  }

  fn selected(&self, range: Range<usize>) -> Option<SyntaxNode> {
    let mut tokens = self
      .root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| {
        !self.language.trivia(token.kind())
          && range.start <= usize::from(token.text_range().start())
          && usize::from(token.text_range().end()) <= range.end
      });

    let first = tokens.next()?;

    let last = tokens.last().unwrap_or_else(|| first.clone());

    let selection =
      TextRange::new(first.text_range().start(), last.text_range().end());

    first
      .parent_ancestors()
      .filter(|node| node.text_range() == selection && node.parent().is_some())
      .last()
  }

  pub(crate) fn shift(edits: &[Edit], offset: usize) -> Option<usize> {
    let mut added = 0;

    let mut removed = 0;

    for edit in edits {
      if edit.range.start == offset && !edit.range.is_empty() {
        if edit.text.is_empty() {
          return None;
        }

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

  fn unresolved(index: &Index) -> usize {
    index
      .references
      .iter()
      .filter(|reference| {
        reference.resolved.is_none()
          && reference.builtin.is_none()
          && index.checked(reference)
      })
      .count()
  }

  fn with_index(
    language: &'a Language,
    parse: &'a Parse,
    index: Cow<'a, Index>,
  ) -> Self {
    Self {
      bound: OnceCell::new(),
      index,
      language,
      parse,
      root: parse.syntax(),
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
  fn bound() {
    let language = include_str!("../../../examples/python.langue")
      .parse::<Language>()
      .unwrap();

    let parse = language.parse("def\n e\n");

    let semantics = Semantics::new(&language, &parse);

    assert_eq!(
      semantics
        .bound()
        .references
        .iter()
        .map(SyntaxToken::text)
        .collect::<Vec<&str>>(),
      ["e"],
    );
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
  fn extract() {
    #[track_caller]
    fn case(text: &str, selection: &str, expected: Option<&str>) {
      let language = r"
        grammar foo;
        kind bar: sequential;
        token name = /[a-z]+/;
        trivia space = /\s+/;
        Items = Item*;
        Item @inline = Let | Use | Block;
        Let = 'let' name @def(bar) '=' Expr ';';
        Use = 'use' Expr ';';
        Block @scope = '{' Item* '}';
        Expr =
          | Add: Expr '+' Expr @prec(1, left)
          | Mul: Expr '*' Expr @prec(2, left)
          | Group: '(' Expr ')'
          | Name: name @ref(bar);
      "
      .parse::<Language>()
      .unwrap();

      let parse = language.parse(text);

      let semantics = Semantics::new(&language, &parse);

      let start = text.find(selection).unwrap();

      let actual =
        semantics
          .extract(start..start + selection.len(), "x")
          .map(|edits| {
            let mut text = text.to_owned();

            for edit in edits.iter().rev() {
              edit.apply(&mut text);
            }

            text
          });

      assert_eq!(actual.as_deref(), expected);
    }

    case(
      "let a = b; use a + b * a;",
      "b * a",
      Some("let a = b; let x = b * a; use a + x;"),
    );
    case("use a + b;", " a + b", Some("let x = a + b ;\nuse x;"));
    case(
      "let a = b;\n{\n  use a * (b + a);\n}",
      "b + a",
      Some("let a = b;\n{\n  let x = b + a;\n  use a * (x);\n}"),
    );
    case("let x = b; use x + b;", "b", None);
    case("let a = b; use a + b;", "a +", None);
  }

  #[test]
  fn extract_indented() {
    let language = include_str!("../../../examples/python.langue")
      .parse::<Language>()
      .unwrap();

    let text = "if a:\n    print([b,\n          c])\n";

    let parse = language.parse(text);

    let start = text.find('[').unwrap();

    let mut text = text.to_owned();

    for edit in Semantics::new(&language, &parse)
      .extract(start..text.find(']').unwrap() + 1, "x")
      .unwrap()
      .iter()
      .rev()
    {
      edit.apply(&mut text);
    }

    assert_eq!(text, "if a:\n    x = [b,\n          c]\n    print(x)\n");
  }

  #[test]
  fn inline() {
    #[track_caller]
    fn case(text: &str, offset: u32, expected: Option<&str>) {
      let language = r"
        grammar foo;
        kind bar: sequential;
        token name = /[a-z]+/;
        trivia space = /\s+/;
        Items = Item*;
        Item @inline = Let | Use;
        Let = 'let' name @def(bar) '=' Expr ';';
        Use = 'use' Expr ';';
        Expr =
          | Add: Expr '+' Expr @prec(1, left)
          | Mul: Expr '*' Expr @prec(2, left)
          | Group: '(' Expr ')'
          | Name: name @ref(bar);
      "
      .parse::<Language>()
      .unwrap();

      let parse = language.parse(text);

      let semantics = Semantics::new(&language, &parse);

      let actual = semantics.inline(&token(&semantics, offset)).map(|edits| {
        let mut text = text.to_owned();

        for edit in edits.iter().rev() {
          edit.apply(&mut text);
        }

        text
      });

      assert_eq!(actual.as_deref(), expected);
    }

    case(
      "let a = b + c; use a * a;",
      19,
      Some("use (b + c) * (b + c);"),
    );
    case("let a = b; let b = c; use a;", 4, None);
  }

  #[test]
  fn inline_indented() {
    let language = include_str!("../../../examples/python.langue")
      .parse::<Language>()
      .unwrap();

    let text = "if a:\n    x = [b,\n         c]\n    print(x)\n";

    let parse = language.parse(text);

    let semantics = Semantics::new(&language, &parse);

    let offset = u32::try_from(text.rfind('x').unwrap()).unwrap();

    let mut text = text.to_owned();

    for edit in semantics
      .inline(&token(&semantics, offset))
      .unwrap()
      .iter()
      .rev()
    {
      edit.apply(&mut text);
    }

    assert_eq!(text, "if a:\n    print([b,\n         c])\n");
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
