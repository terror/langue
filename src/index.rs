use super::*;

#[derive(Debug, Default)]
pub(crate) struct Index {
  pub(crate) definitions: Vec<Definition>,
  pub(crate) references: Vec<Reference>,
  pub(crate) scopes: Vec<Scope>,
}

impl Index {
  fn ancestors(scopes: &[Scope], scope: usize) -> impl Iterator<Item = usize> {
    iter::successors(Some(scope), |scope| scopes[*scope].parent)
  }

  pub(crate) fn definition_at(&self, offset: usize) -> Option<usize> {
    self.occurrence_at(offset).map(|(_, definition)| definition)
  }

  pub(crate) fn diagnostics(&self, language: &Language) -> Vec<Diagnostic> {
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
      .filter(|reference| {
        reference.resolved.is_none() && reference.builtin.is_none()
      })
      .map(|reference| {
        Diagnostic::new(
          format!(
            "undefined {} `{}`",
            reference
              .kinds
              .iter()
              .map(|kind| language.kinds[*kind].name.as_str())
              .collect::<Vec<&str>>()
              .join(" or "),
            reference.name,
          ),
          reference.range.clone(),
        )
      });

    let mut diagnostics =
      duplicates.chain(undefined).collect::<Vec<Diagnostic>>();

    diagnostics.sort_by_key(|diagnostic| diagnostic.range.start);

    diagnostics
  }

  pub(crate) fn new(language: &Language, parse: &Parse) -> Self {
    let mut index = Self::default();

    let mut stack = Vec::new();

    let scope = |node: &SyntaxNode| {
      node.kind() == SyntaxKind::ROOT || language.scope(node.kind())
    };

    for event in parse.syntax().preorder_with_tokens() {
      match event {
        WalkEvent::Enter(NodeOrToken::Node(node)) => {
          if scope(&node) {
            stack.push(index.scopes.len());

            index.scopes.push(Scope {
              definitions: HashMap::new(),
              parent: stack.iter().rev().nth(1).copied(),
              range: node.text_range().into(),
            });
          }
        }
        WalkEvent::Leave(NodeOrToken::Node(node)) => {
          if scope(&node) {
            stack.pop();
          }
        }
        WalkEvent::Enter(NodeOrToken::Token(token)) => {
          let range = Range::<usize>::from(token.text_range());

          let Some(binding) = parse.bindings.get(&range.start) else {
            continue;
          };

          let name = token.text().to_owned();

          match binding {
            Binding::Definition { kind, outer } => {
              let scope = stack
                .iter()
                .rev()
                .nth(usize::from(*outer))
                .or(stack.first())
                .copied()
                .unwrap_or_default();

              index.scopes[scope]
                .definitions
                .entry(name.clone())
                .or_default()
                .push(index.definitions.len());

              index.definitions.push(Definition {
                kind: *kind,
                name,
                node: token
                  .parent()
                  .map_or(range.clone(), |node| node.text_range().into()),
                range,
                scope,
                token: token.kind(),
              });
            }
            Binding::Reference { kinds } => {
              index.references.push(Reference {
                builtin: kinds
                  .iter()
                  .copied()
                  .find(|kind| language.kinds[*kind].builtins.contains(&name)),
                kinds: kinds.clone(),
                name,
                range,
                resolved: None,
                scope: stack.last().copied().unwrap_or_default(),
              });
            }
          }
        }
        WalkEvent::Leave(NodeOrToken::Token(_)) => {}
      }
    }

    for reference in &mut index.references {
      reference.resolved = Self::ancestors(&index.scopes, reference.scope)
        .find_map(|scope| {
          index.scopes[scope]
            .definitions
            .get(&reference.name)?
            .iter()
            .copied()
            .find(|definition| {
              let definition = &index.definitions[*definition];
              reference.kinds.contains(&definition.kind)
                && definition.visible(language, reference.range.start)
            })
        });
    }

    index
  }

  pub(crate) fn occurrence_at(
    &self,
    offset: usize,
  ) -> Option<(Range<usize>, usize)> {
    let at = |range: &Range<usize>| (range.start..=range.end).contains(&offset);

    self
      .definitions
      .iter()
      .position(|definition| at(&definition.range))
      .map(|definition| {
        (self.definitions[definition].range.clone(), definition)
      })
      .or_else(|| {
        let reference = self
          .references
          .iter()
          .find(|reference| at(&reference.range))?;

        Some((reference.range.clone(), reference.resolved?))
      })
  }

  pub(crate) fn references_to(
    &self,
    definition: usize,
  ) -> impl Iterator<Item = &Reference> {
    self
      .references
      .iter()
      .filter(move |reference| reference.resolved == Some(definition))
  }

  pub(crate) fn visible(
    &self,
    language: &Language,
    offset: usize,
  ) -> Vec<&Definition> {
    let Some(scope) = self.scopes.iter().rposition(|scope| {
      (scope.range.start..=scope.range.end).contains(&offset)
    }) else {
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
      Index::new(&language, &parse).diagnostics(&language),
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
        Index::new(&language, &parse).diagnostics(&language),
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
    case(29, &["a", "b", "c"]);
  }
}
