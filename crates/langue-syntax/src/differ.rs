use super::*;

pub struct Differ<'a> {
  language: &'a Language,
}

impl<'a> Differ<'a> {
  fn align(
    &self,
    old: &[SyntaxElement],
    new: &[SyntaxElement],
    changes: &mut Vec<Change>,
  ) {
    let old_kinds = old
      .iter()
      .map(SyntaxElement::kind)
      .collect::<Vec<SyntaxKind>>();

    let new_kinds = new
      .iter()
      .map(SyntaxElement::kind)
      .collect::<Vec<SyntaxKind>>();

    for operation in
      capture_diff_slices(Algorithm::Myers, &old_kinds, &new_kinds)
    {
      let (tag, old_range, new_range) = operation.as_tag_tuple();

      if tag == DiffTag::Equal {
        for (old, new) in old[old_range].iter().zip(&new[new_range]) {
          self.element(old, new, changes);
        }

        continue;
      }

      for old in &old[old_range] {
        changes.push(Change::Delete {
          kind: old.kind(),
          old: self.range(old),
        });
      }

      for new in &new[new_range] {
        changes.push(Change::Insert {
          kind: new.kind(),
          new: self.range(new),
        });
      }
    }
  }

  fn children(&self, node: &SyntaxNode) -> Vec<SyntaxElement> {
    node
      .children_with_tokens()
      .filter(|element| !self.language.trivia(element.kind()))
      .collect()
  }

  #[must_use]
  pub fn diff(&self, old: &SyntaxNode, new: &SyntaxNode) -> Vec<Change> {
    let mut changes = Vec::new();

    self.elements(&self.children(old), &self.children(new), &mut changes);

    changes
  }

  fn element(
    &self,
    old: &SyntaxElement,
    new: &SyntaxElement,
    changes: &mut Vec<Change>,
  ) {
    if let (NodeOrToken::Node(old), NodeOrToken::Node(new)) = (old, new) {
      self.elements(&self.children(old), &self.children(new), changes);
      return;
    }

    if self.key(old) != self.key(new) {
      changes.push(Change::Update {
        kind: old.kind(),
        new: self.range(new),
        old: self.range(old),
      });
    }
  }

  fn elements(
    &self,
    old: &[SyntaxElement],
    new: &[SyntaxElement],
    changes: &mut Vec<Change>,
  ) {
    let old_keys = old
      .iter()
      .map(|element| self.key(element))
      .collect::<Vec<u64>>();

    let new_keys = new
      .iter()
      .map(|element| self.key(element))
      .collect::<Vec<u64>>();

    for operation in capture_diff_slices(Algorithm::Myers, &old_keys, &new_keys)
    {
      let (tag, old_range, new_range) = operation.as_tag_tuple();

      if tag != DiffTag::Equal {
        self.align(&old[old_range], &new[new_range], changes);
      }
    }
  }

  pub(crate) fn key(&self, element: &SyntaxElement) -> u64 {
    let mut hasher = FxHasher::default();

    let NodeOrToken::Node(node) = element else {
      element.kind().hash(&mut hasher);
      Self::text(element).hash(&mut hasher);
      return hasher.finish();
    };

    for event in node.preorder_with_tokens() {
      match event {
        WalkEvent::Enter(element) if !self.language.trivia(element.kind()) => {
          element.kind().hash(&mut hasher);
          Self::text(&element).hash(&mut hasher);
        }
        WalkEvent::Enter(_) => {}
        WalkEvent::Leave(_) => None::<&str>.hash(&mut hasher),
      }
    }

    hasher.finish()
  }

  #[must_use]
  pub fn new(language: &'a Language) -> Self {
    Self { language }
  }

  fn range(&self, element: &SyntaxElement) -> Range<usize> {
    let tokens = match element {
      NodeOrToken::Node(node) => node
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !self.language.trivia(token.kind()))
        .collect::<Vec<SyntaxToken>>(),
      NodeOrToken::Token(token) => vec![token.clone()],
    };

    let range = match (tokens.first(), tokens.last()) {
      (Some(first), Some(last)) => first.text_range().cover(last.text_range()),
      _ => element.text_range(),
    };

    range.into()
  }

  fn text(element: &SyntaxElement) -> Option<&str> {
    match element {
      NodeOrToken::Node(_) => None,
      NodeOrToken::Token(token) => Some(token.text()),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn diff() {
    #[track_caller]
    fn case(old: &str, new: &str, expected: &[&str]) {
      let language = "
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = /\\s+/;
        Baz = Qux*;
        Qux = 'let' bar '=' bar ';';
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Differ::new(&language)
          .diff(&language.parse(old).syntax(), &language.parse(new).syntax())
          .into_iter()
          .map(|change| format!(
            "{} {:?} {:?}",
            language.name(change.kind()),
            change.old_range(),
            change.new_range(),
          ))
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case("let a = b;", "let  a =\n b;", &[]);
    case("let a = b;", "let a = c;", &["bar Some(8..9) Some(8..9)"]);
    case(
      "let a = b;",
      "let a = b; let c = d;",
      &["Qux None Some(11..21)"],
    );
    case(
      "let a = b; let c = d;",
      "let c = d;",
      &["Qux Some(0..10) None"],
    );
    case(
      "let a = b; let c = d;",
      "let a = e; let c = f;",
      &["bar Some(8..9) Some(8..9)", "bar Some(19..20) Some(19..20)"],
    );
  }
}
