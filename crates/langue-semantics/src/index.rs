use super::*;

#[derive(Clone, Debug, Default)]
pub struct Index {
  pub definitions: Vec<DefinitionData>,
  pub imports: Vec<Import>,
  pub references: Vec<Reference>,
  pub scopes: Vec<Scope>,
}

impl Index {
  pub(crate) fn ancestors(
    scopes: &[Scope],
    scope: usize,
  ) -> impl Iterator<Item = usize> {
    iter::successors(Some(scope), |scope| scopes[*scope].parent)
  }

  pub(crate) fn checked(&self, reference: &Reference) -> bool {
    match reference.lookup {
      Lookup::Lexical => true,
      Lookup::Member { qualifier } => self.members(qualifier).is_some(),
      Lookup::Opaque => false,
    }
  }

  #[must_use]
  pub fn definition_at(&self, offset: usize) -> Option<usize> {
    self.occurrence_at(offset).map(|(_, definition)| definition)
  }

  pub fn diagnostics(
    &self,
    language: &Language,
    parse: &Parse,
    external: impl Fn(&Reference) -> bool,
  ) -> Vec<Diagnostic> {
    let duplicates = self
      .scopes
      .iter()
      .flat_map(|scope| scope.definitions.values())
      .flat_map(|definitions| {
        definitions
          .iter()
          .enumerate()
          .filter_map(|(i, definition)| {
            let definition = &self.definitions[*definition];

            if definition.rebind {
              return None;
            }

            let first = definitions[..i]
              .iter()
              .map(|other| &self.definitions[*other])
              .find(|other| other.kind == definition.kind)?;

            Some(
              Diagnostic::new(
                format!("duplicate definition of `{}`", definition.name),
                definition.range.clone(),
              )
              .code("duplicate_definition")
              .label("first defined here", first.range.clone()),
            )
          })
      });

    let undefined = self
      .references
      .iter()
      .filter(|reference| self.checked(reference) && !external(reference))
      .filter_map(|reference| self.undefined(language, reference));

    let mut diagnostics = duplicates
      .chain(undefined)
      .chain(self.unused(language, parse))
      .collect::<Vec<Diagnostic>>();

    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);

    diagnostics
  }

  pub(crate) fn duplicated(&self, definition: usize) -> bool {
    let data = &self.definitions[definition];

    self.scopes[data.scope]
      .definitions
      .get(&data.name)
      .is_some_and(|definitions| {
        definitions.iter().any(|other| {
          *other != definition && self.definitions[*other].kind == data.kind
        })
      })
  }

  pub fn exports(
    &self,
    language: &Language,
  ) -> impl Iterator<Item = &DefinitionData> {
    self
      .definitions
      .iter()
      .filter(move |definition| definition.exported(language))
  }

  pub(crate) fn find(
    &self,
    language: &Language,
    scope: usize,
    reference: &Reference,
  ) -> Option<usize> {
    let mut visible = self.scopes[scope]
      .definitions
      .get(&reference.name)?
      .iter()
      .copied()
      .filter(|definition| {
        let definition = &self.definitions[*definition];
        reference.kinds.contains(&definition.kind)
          && definition.visible(language, reference.range.start)
      });

    let first = visible.next()?;

    Some(
      visible
        .rfind(|definition| self.definitions[*definition].rebind)
        .unwrap_or(first),
    )
  }

  #[must_use]
  pub fn first_reference(&self, range: &Range<usize>) -> Option<usize> {
    let reference = self
      .references
      .partition_point(|reference| reference.range.start < range.start);

    self
      .references
      .get(reference)
      .filter(|reference| reference.range.end <= range.end)
      .map(|_| reference)
  }

  pub fn items(
    &self,
  ) -> impl Iterator<Item = (&DefinitionData, Option<&DefinitionData>)> {
    let owners = self
      .definitions
      .iter()
      .filter_map(|definition| Some((definition.members?, definition)))
      .collect::<FxHashMap<usize, &DefinitionData>>();

    self.definitions.iter().filter_map(move |definition| {
      if definition.scope == 0 {
        return Some((definition, None));
      }

      Some((definition, Some(*owners.get(&definition.scope)?)))
    })
  }

  pub fn kinds(
    &self,
    external: impl Fn(&Reference) -> Option<usize>,
  ) -> FxHashMap<usize, (usize, bool)> {
    let definitions = self
      .definitions
      .iter()
      .map(|definition| (definition.range.start, (definition.kind, true)));

    let references = self.references.iter().filter_map(|reference| {
      let kind = match reference.resolved {
        Some(definition) => self.definitions[definition].kind,
        None => reference.builtin.or_else(|| external(reference))?,
      };

      Some((reference.range.start, (kind, false)))
    });

    definitions.chain(references).collect()
  }

  pub(crate) fn members(&self, reference: usize) -> Option<usize> {
    iter::successors(self.references[reference].resolved, |definition| {
      self.references[self.definitions[*definition].typed?].resolved
    })
    .take(self.definitions.len())
    .find_map(|definition| self.definitions[definition].members)
  }

  #[must_use]
  pub fn new(language: &Language, parse: &Parse) -> Self {
    Indexer::build(language, parse)
  }

  #[must_use]
  pub fn occurrence_at(&self, offset: usize) -> Option<(Range<usize>, usize)> {
    if let Some(definition) = self
      .definitions
      .iter()
      .position(|definition| definition.range.touches(offset))
    {
      return Some((self.definitions[definition].range.clone(), definition));
    }

    let reference = self.reference_at(offset)?;

    Some((reference.range.clone(), reference.resolved?))
  }

  #[must_use]
  pub fn reference_at(&self, offset: usize) -> Option<&Reference> {
    self
      .references
      .iter()
      .find(|reference| reference.range.touches(offset))
  }

  #[must_use]
  pub fn reference_starting_at(&self, start: usize) -> Option<usize> {
    self
      .references
      .binary_search_by_key(&start, |reference| reference.range.start)
      .ok()
  }

  pub(crate) fn shapes(&self, language: &Language) -> BTreeSet<Shape> {
    let mut stack = self
      .definitions
      .iter()
      .enumerate()
      .filter(|(_, definition)| definition.exported(language))
      .map(|(i, definition)| (vec![definition.name.clone()], i))
      .collect::<Vec<(Vec<String>, usize)>>();

    let mut shapes = BTreeSet::new();

    while let Some((path, definition)) = stack.pop() {
      let data = &self.definitions[definition];

      if let Some(members) = data.members {
        for member in self.scopes[members].definitions.values().flatten() {
          let mut path = path.clone();
          path.push(self.definitions[*member].name.clone());
          stack.push((path, *member));
        }
      }

      shapes.insert(Shape {
        kind: data.kind,
        members: data.members.is_some(),
        path,
        typed: data
          .typed
          .map(|reference| self.references[reference].name.clone()),
      });
    }

    shapes
  }

  pub(crate) fn undefined(
    &self,
    language: &Language,
    reference: &Reference,
  ) -> Option<Diagnostic> {
    if reference.resolved.is_some() || reference.builtin.is_some() {
      return None;
    }

    let kinds = language.kind_list(&reference.kinds);

    let (code, message) = match reference.lookup {
      Lookup::Lexical | Lookup::Opaque => (
        "undefined_name",
        format!("undefined {kinds} `{}`", reference.name),
      ),
      Lookup::Member { qualifier } => (
        "undefined_member",
        format!(
          "`{}` has no {kinds} `{}`",
          self.references[qualifier].name, reference.name,
        ),
      ),
    };

    Some(Diagnostic::new(message, reference.range.clone()).code(code))
  }

  fn unused(&self, language: &Language, parse: &Parse) -> Vec<Diagnostic> {
    let used = self
      .references
      .iter()
      .filter_map(|reference| reference.resolved)
      .collect::<FxHashSet<usize>>();

    self
      .definitions
      .iter()
      .enumerate()
      .filter(|(i, definition)| {
        definition.kind(language).warn_unused
          && !used.contains(i)
          && !definition.exported(language)
      })
      .map(|(_, definition)| definition.unused(language, parse))
      .collect()
  }

  #[must_use]
  pub fn update(self, language: &Language, old: &Parse, new: &Parse) -> Self {
    Indexer::reindex(language, self, old, new)
      .unwrap_or_else(|| Self::new(language, new))
  }

  #[must_use]
  pub fn visible(
    &self,
    language: &Language,
    offset: usize,
  ) -> Vec<&DefinitionData> {
    let Some(scope) = self
      .scopes
      .iter()
      .rposition(|scope| scope.parent.is_none() || scope.contains(offset))
    else {
      return Vec::new();
    };

    let mut names = HashSet::new();

    Self::ancestors(&self.scopes, scope)
      .flat_map(|scope| {
        self.definitions.iter().filter(move |definition| {
          definition.scope == scope && definition.visible(language, offset)
        })
      })
      .filter(|definition| names.insert(definition.name.as_str()))
      .collect()
  }

  #[must_use]
  pub fn visible_members(
    &self,
    language: &Language,
    qualifier: usize,
    offset: usize,
  ) -> Vec<&DefinitionData> {
    let Some(scope) = self.members(qualifier) else {
      return Vec::new();
    };

    let mut names = HashSet::new();

    self
      .definitions
      .iter()
      .filter(|definition| {
        definition.scope == scope && definition.visible(language, offset)
      })
      .filter(|definition| names.insert(definition.name.as_str()))
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn update() {
    #[track_caller]
    fn case(grammar: &str, text: &str) {
      fn normalize(index: &Index) -> String {
        let scopes = index
          .scopes
          .iter()
          .map(|scope| {
            let mut definitions = scope
              .definitions
              .iter()
              .collect::<Vec<(&String, &Vec<usize>)>>();
            definitions.sort();
            format!("{:?} {:?} {definitions:?}", scope.parent, scope.range)
          })
          .collect::<Vec<String>>();

        format!(
          "{:?}\n{:?}\n{:?}\n{scopes:?}",
          index.definitions, index.imports, index.references,
        )
      }

      let language = grammar.parse::<Language>().unwrap();

      let parse = language.parse(text);

      let index = Index::new(&language, &parse);

      let offsets = (0..text.len())
        .step_by(5)
        .filter(|offset| text.is_char_boundary(*offset));

      for offset in offsets {
        let end = text[offset..]
          .chars()
          .next()
          .map_or(offset, |character| offset + character.len_utf8());

        for (range, replacement) in [
          (offset..offset, " "),
          (offset..offset, "a"),
          (offset..offset, "x;"),
          (offset..offset, "x."),
          (offset..end, ""),
        ] {
          let edit = Edit {
            range,
            text: replacement.into(),
          };

          let mut edited = text.to_owned();

          edit.apply(&mut edited);

          let reparsed = language.reparse(&parse, &edit, &edited);

          assert_eq!(
            normalize(&index.clone().update(&language, &parse, &reparsed)),
            normalize(&Index::new(&language, &reparsed)),
            "{edit:?}",
          );
        }
      }
    }

    case(
      include_str!("../../../examples/lua.langue"),
      include_str!("../../../examples/lua.lua"),
    );
    case(
      include_str!("../../../examples/modules.langue"),
      include_str!("../../../examples/modules.mod"),
    );
    case(
      include_str!("../../../examples/just.langue"),
      include_str!("../../../examples/just.just"),
    );
    case(
      include_str!("../../../examples/struk.langue"),
      include_str!("../../../examples/struk.struk"),
    );
    case(include_str!("../../../examples/struk.langue"), " fn  l");
    case(include_str!("../../../examples/struk.langue"), "fn U ;t");
    case(include_str!("../../../examples/python.langue"), "def\n e\n");
  }

  const GRAMMAR: &str = r"
    grammar foo;
    kind function: hoisted;
    kind variable: sequential;
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = Item*;
    Item @inline = Function | Let | Use;
    Function @scope = 'fn' name @def(function, outer) '{' Item* '}';
    Let = 'let' name @def(variable) ';';
    Use = 'use' name @ref(function | variable) ';';
  ";

  #[test]
  fn build() {
    #[track_caller]
    fn case(grammar: &str, text: &str) {
      let language = grammar.parse::<Language>().unwrap();

      let ends = (0..=text.len())
        .step_by(7)
        .filter(|end| text.is_char_boundary(*end));

      for end in ends {
        let parse = language.parse(&text[..end]);

        assert_eq!(
          format!("{:?}", Indexer::build(&language, &parse)),
          format!("{:?}", Indexer::index(&language, &parse, |_| {})),
          "{end}",
        );
      }
    }

    case(
      include_str!("../../../examples/graphql.langue"),
      include_str!("../../../examples/graphql.graphql"),
    );
    case(
      include_str!("../../../examples/just.langue"),
      include_str!("../../../examples/just.just"),
    );
    case(
      include_str!("../../../examples/lua.langue"),
      include_str!("../../../examples/lua.lua"),
    );
    case(
      include_str!("../../../examples/modules.langue"),
      include_str!("../../../examples/modules.mod"),
    );
    case(
      include_str!("../../../examples/python.langue"),
      include_str!("../../../examples/python.py"),
    );
    case(
      include_str!("../../../examples/sql.langue"),
      include_str!("../../../examples/sql.sql"),
    );
    case(
      include_str!("../../../examples/struk.langue"),
      include_str!("../../../examples/struk.struk"),
    );
  }

  #[test]
  fn codes() {
    let language = r"
      grammar foo;
      kind bar: hoisted;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = Item*;
      Item @inline = Def | Use;
      Def @scope = 'def' name @def(bar, members) '{' Item* '}';
      Use = 'use' name @ref(bar) ('.' name @ref(bar, member))? ';';
    "
    .parse::<Language>()
    .unwrap();

    let parse = language.parse("def a {} def a {} use b; use a.c;");

    assert_eq!(
      Index::new(&language, &parse)
        .diagnostics(&language, &parse, |_| false)
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect::<Vec<Option<&str>>>(),
      [
        Some("duplicate_definition"),
        Some("undefined_name"),
        Some("undefined_member"),
      ],
    );
  }

  #[test]
  fn exports() {
    let language = GRAMMAR
      .replace("hoisted", "hoisted @export")
      .parse::<Language>()
      .unwrap();

    let parse = language.parse("fn a { fn b {} } let c;");

    assert_eq!(
      Index::new(&language, &parse)
        .exports(&language)
        .map(|definition| definition.name.as_str())
        .collect::<Vec<&str>>(),
      ["a"],
    );
  }

  #[test]
  fn unused() {
    #[track_caller]
    fn case(export: &str, expected: &[Diagnostic]) {
      let language = format!(
        r"
          grammar foo;
          kind bar: sequential @unused{export};
          token name = /[a-z]+/;
          trivia space = /\s+/;
          Items = Item*;
          Item @inline = Def | Pair;
          Def = 'def' name @def(bar) ('=' name @ref(bar))? ';';
          Pair @scope = '(' Param ')';
          Param = name @def(bar);
        "
      )
      .parse::<Language>()
      .unwrap();

      let parse = language.parse("def a; def b = a; (c) def d;");

      assert_eq!(
        Index::new(&language, &parse).diagnostics(&language, &parse, |_| false),
        expected,
      );
    }

    let unused = |name: &str, range: Range<usize>| {
      Diagnostic::warning(format!("unused bar `{name}`"), range)
        .code("unused_definition")
        .tag(Tag::Unnecessary)
    };

    case(
      "",
      &[
        unused("b", 11..12),
        unused("c", 19..20),
        unused("d", 26..27).fix(
          "Remove unused bar `d`",
          vec![Edit {
            range: 21..28,
            text: String::new(),
          }],
        ),
      ],
    );

    case(" @export", &[unused("c", 19..20)]);
  }

  #[test]
  fn visible() {
    #[track_caller]
    fn case(offset: usize, expected: &[&str]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let parse = language.parse("let a; fn b { let d; } let c;");

      assert_eq!(
        Index::new(&language, &parse)
          .visible(&language, offset)
          .iter()
          .map(|definition| definition.name.as_str())
          .collect::<Vec<&str>>(),
        expected,
      );
    }

    case(0, &["b"]);
    case(13, &["a", "b"]);
    case(21, &["d", "a", "b"]);
    case(22, &["a", "b"]);
    case(29, &["a", "b", "c"]);
  }
}
