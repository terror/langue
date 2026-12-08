use super::*;

#[derive(Clone, Debug, Default)]
pub(crate) struct Index {
  pub(crate) definitions: Vec<Definition>,
  pub(crate) imports: Vec<String>,
  pub(crate) references: Vec<Reference>,
  pub(crate) scopes: Vec<Scope>,
}

impl Index {
  pub(crate) fn ancestors(
    scopes: &[Scope],
    scope: usize,
  ) -> impl Iterator<Item = usize> {
    iter::successors(Some(scope), |scope| scopes[*scope].parent)
  }

  fn checked(&self, reference: &Reference) -> bool {
    match reference.lookup {
      Lookup::Lexical => true,
      Lookup::Member { qualifier } => self.members(qualifier).is_some(),
      Lookup::Opaque => false,
    }
  }

  pub(crate) fn definition_at(&self, offset: usize) -> Option<usize> {
    self.occurrence_at(offset).map(|(_, definition)| definition)
  }

  pub(crate) fn diagnostics(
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
        definitions.iter().enumerate().filter(|(i, definition)| {
          definitions[..*i].iter().any(|other| {
            self.definitions[*other].kind == self.definitions[**definition].kind
          })
        })
      })
      .map(|(_, definition)| {
        let definition = &self.definitions[*definition];
        Diagnostic::new(
          format!("duplicate definition of `{}`", definition.name),
          definition.range.clone(),
        )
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

  pub(crate) fn exports(
    &self,
    language: &Language,
  ) -> impl Iterator<Item = &Definition> {
    self
      .definitions
      .iter()
      .filter(move |definition| definition.exported(language))
  }

  fn find(
    &self,
    language: &Language,
    scope: usize,
    reference: &Reference,
  ) -> Option<usize> {
    self.scopes[scope]
      .definitions
      .get(&reference.name)?
      .iter()
      .copied()
      .find(|definition| {
        let definition = &self.definitions[*definition];
        reference.kinds.contains(&definition.kind)
          && definition.visible(language, reference.range.start)
      })
  }

  pub(crate) fn kinds(
    &self,
    external: impl Fn(&Reference) -> Option<usize>,
  ) -> HashMap<usize, (usize, bool)> {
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
    self.definitions[self.references[reference].resolved?].members
  }

  pub(crate) fn new(language: &Language, parse: &Parse) -> Self {
    Indexer::index(language, parse)
  }

  pub(crate) fn occurrence_at(
    &self,
    offset: usize,
  ) -> Option<(Range<usize>, usize)> {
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

  pub(crate) fn reference_at(&self, offset: usize) -> Option<&Reference> {
    self
      .references
      .iter()
      .find(|reference| reference.range.touches(offset))
  }

  pub(crate) fn reference_starting_at(&self, start: usize) -> Option<usize> {
    self
      .references
      .binary_search_by_key(&start, |reference| reference.range.start)
      .ok()
  }

  pub(crate) fn resolve(
    &self,
    language: &Language,
    reference: &Reference,
  ) -> Option<usize> {
    match reference.lookup {
      Lookup::Lexical => Self::ancestors(&self.scopes, reference.scope)
        .find_map(|scope| self.find(language, scope, reference)),
      Lookup::Member { qualifier } => {
        self.find(language, self.members(qualifier)?, reference)
      }
      Lookup::Opaque => None,
    }
  }

  fn undefined(
    &self,
    language: &Language,
    reference: &Reference,
  ) -> Option<Diagnostic> {
    if reference.resolved.is_some() || reference.builtin.is_some() {
      return None;
    }

    let kinds = language.kind_names(&reference.kinds, " or ");

    let message = match reference.lookup {
      Lookup::Lexical | Lookup::Opaque => {
        format!("undefined {kinds} `{}`", reference.name)
      }
      Lookup::Member { qualifier } => format!(
        "`{}` has no {kinds} `{}`",
        self.references[qualifier].name, reference.name,
      ),
    };

    Some(Diagnostic::new(message, reference.range.clone()))
  }

  fn unused(&self, language: &Language, parse: &Parse) -> Vec<Diagnostic> {
    let used = self
      .references
      .iter()
      .filter_map(|reference| reference.resolved)
      .collect::<HashSet<usize>>();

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

  pub(crate) fn visible(
    &self,
    language: &Language,
    offset: usize,
  ) -> Vec<&Definition> {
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

  pub(crate) fn visible_members(
    &self,
    language: &Language,
    qualifier: usize,
    offset: usize,
  ) -> Vec<&Definition> {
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
  fn diagnostics() {
    let language = GRAMMAR.parse::<Language>().unwrap();

    let parse = language.parse("let a; let a; fn a {} use b;");

    assert_eq!(
      Index::new(&language, &parse).diagnostics(&language, &parse, |_| false),
      vec![
        Diagnostic::new("duplicate definition of `a`", 11..12),
        Diagnostic::new("undefined function or variable `b`", 26..27),
      ],
    );
  }

  #[test]
  fn examples() {
    #[track_caller]
    fn case(grammar: &str, text: &str) {
      let language = grammar.parse::<Language>().unwrap();

      let parse = language.parse(text);

      assert_eq!(
        Index::new(&language, &parse).diagnostics(&language, &parse, |_| false),
        Vec::new(),
      );
    }

    case(
      include_str!("../examples/graphql.langue"),
      include_str!("../examples/graphql.graphql"),
    );
    case(
      include_str!("../examples/just.langue"),
      include_str!("../examples/just.just"),
    );
    case(
      include_str!("../examples/langue.langue"),
      include_str!("../examples/langue.langue"),
    );
    case(
      include_str!("../examples/langue.langue"),
      include_str!("../examples/lua.langue"),
    );
    case(
      include_str!("../examples/lua.langue"),
      include_str!("../examples/lua.lua"),
    );
    case(
      include_str!("../examples/modules.langue"),
      include_str!("../examples/modules.mod"),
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
  fn members() {
    #[track_caller]
    fn case(
      text: &str,
      expected: &[(usize, Option<usize>)],
      diagnostics: &[Diagnostic],
    ) {
      let language = r"
        grammar foo;
        kind module: hoisted;
        kind variable: sequential;
        token name = /[a-z]+/;
        trivia space = /\s+/;
        Items = Item*;
        Item @inline = Module | Let | Use | Import;
        Module @scope = 'mod' name @def(module, members) '{' Item* '}';
        Let = 'let' name @def(variable) ';';
        Use = 'use' Expr ';';
        Import = 'import' name @ref(module) ('::' name @ref(module | variable, member))* ';';
        Expr =
          | Member: Expr '.' name @ref(module | variable, member) @prec(1, postfix)
          | Call: Expr '(' ')' @prec(1, postfix)
          | Name: name @ref(module | variable);
      "
      .parse::<Language>()
      .unwrap();

      let parse = language.parse(text);

      assert_eq!(parse.errors, Vec::new());

      let index = Index::new(&language, &parse);

      assert_eq!(
        index
          .references
          .iter()
          .map(|reference| {
            (
              reference.range.start,
              reference
                .resolved
                .map(|definition| index.definitions[definition].range.start),
            )
          })
          .collect::<Vec<(usize, Option<usize>)>>(),
        expected,
      );

      assert_eq!(index.diagnostics(&language, &parse, |_| false), diagnostics);
    }

    case(
      "mod a { let b; } use a.b;",
      &[(21, Some(4)), (23, Some(12))],
      &[],
    );
    case(
      "mod a { mod b { let c; } } use a.b.c;",
      &[(31, Some(4)), (33, Some(12)), (35, Some(20))],
      &[],
    );
    case(
      "mod a { let b; } use b;",
      &[(21, None)],
      &[Diagnostic::new("undefined module or variable `b`", 21..22)],
    );
    case(
      "mod a { let b; } import a::b;",
      &[(24, Some(4)), (27, Some(12))],
      &[],
    );
    case(
      "mod a { let b; } use a().b;",
      &[(21, Some(4)), (25, None)],
      &[],
    );
    case(
      "mod a { use a.b; let b; }",
      &[(12, Some(4)), (14, None)],
      &[Diagnostic::new("`a` has no module or variable `b`", 14..15)],
    );
    case("let a; use a.b;", &[(11, Some(4)), (13, None)], &[]);
    case(
      "use a.b;",
      &[(4, None), (6, None)],
      &[Diagnostic::new("undefined module or variable `a`", 4..5)],
    );
  }

  #[test]
  fn resolve() {
    #[track_caller]
    fn case(text: &str, expected: &[(usize, Option<usize>)]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let parse = language.parse(text);

      assert_eq!(parse.errors, Vec::new());

      let index = Index::new(&language, &parse);

      assert_eq!(
        index
          .references
          .iter()
          .map(|reference| {
            (
              reference.range.start,
              reference
                .resolved
                .map(|definition| index.definitions[definition].range.start),
            )
          })
          .collect::<Vec<(usize, Option<usize>)>>(),
        expected,
      );
    }

    case("use a; fn a {}", &[(4, Some(10))]);
    case("use a; let a; use a;", &[(4, None), (18, Some(11))]);
    case(
      "let a; fn b { let a; use a; } use a;",
      &[(25, Some(18)), (34, Some(4))],
    );
    case(
      "fn a { fn b {} use b; } use b;",
      &[(19, Some(10)), (28, None)],
    );
    case("fn a { use a; }", &[(11, Some(3))]);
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
            range: 22..28,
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
