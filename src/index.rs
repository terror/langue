use super::*;

#[derive(Debug, Default)]
pub(crate) struct Index {
  pub(crate) definitions: Vec<Definition>,
  pub(crate) references: Vec<Reference>,
  pub(crate) scopes: Vec<Scope>,
}

impl Index {
  pub(crate) fn definition_at(&self, offset: usize) -> Option<usize> {
    self.occurrence_at(offset).map(|(_, definition)| definition)
  }

  pub(crate) fn diagnostics(&self, language: &Language) -> Vec<Diagnostic> {
    let duplicates = self
      .definitions
      .iter()
      .enumerate()
      .filter(|(i, definition)| {
        self.definitions[..*i].iter().any(|other| {
          other.scope == definition.scope
            && other.kind == definition.kind
            && other.name == definition.name
        })
      })
      .map(|(_, definition)| {
        Diagnostic::new(
          format!("duplicate definition of `{}`", definition.name),
          definition.range.clone(),
        )
      });

    let undefined = self
      .references
      .iter()
      .filter(|reference| reference.resolved.is_none())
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
              index.definitions.push(Definition {
                kind: *kind,
                name,
                node: token
                  .parent()
                  .map_or(range.clone(), |node| node.text_range().into()),
                range,
                scope: stack
                  .iter()
                  .rev()
                  .nth(usize::from(*outer))
                  .or(stack.first())
                  .copied()
                  .unwrap_or_default(),
                token: token.kind(),
              });
            }
            Binding::Reference { kinds } => {
              index.references.push(Reference {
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

    let resolved = index
      .references
      .iter()
      .map(|reference| index.resolve(language, reference))
      .collect::<Vec<Option<usize>>>();

    for (reference, resolved) in index.references.iter_mut().zip(resolved) {
      reference.resolved = resolved;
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

  fn resolve(
    &self,
    language: &Language,
    reference: &Reference,
  ) -> Option<usize> {
    iter::successors(Some(reference.scope), |scope| self.scopes[*scope].parent)
      .find_map(|scope| {
        self.definitions.iter().position(|definition| {
          definition.scope == scope
            && definition.name == reference.name
            && reference.kinds.contains(&definition.kind)
            && (language.kinds[definition.kind].visibility
              == Visibility::Hoisted
              || definition.node.end <= reference.range.start)
        })
      })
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
}
