use super::*;

pub struct Merger<'a> {
  language: &'a Language,
  preserve: bool,
}

impl<'a> Merger<'a> {
  fn aligned(base: &[Piece], ours: &[Piece], theirs: &[Piece]) -> bool {
    base.len() == ours.len()
      && base.len() == theirs.len()
      && base
        .iter()
        .zip(ours)
        .zip(theirs)
        .all(|((base, ours), theirs)| {
          base.element.as_node().is_some()
            && base.element.kind() == ours.element.kind()
            && base.element.kind() == theirs.element.kind()
        })
  }

  fn assemble(&self, base: &str, ours: &str, theirs: &str) -> Option<Assembly> {
    let assembly = self.nodes(
      &self.language.parse(base).syntax(),
      &self.language.parse(ours).syntax(),
      &self.language.parse(theirs).syntax(),
      true,
    )?;

    if assembly.conflicts > 0 {
      return Some(assembly);
    }

    let tokens = self
      .language
      .parse(&assembly.text)
      .syntax()
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| !self.language.trivia(token.kind()))
      .map(|token| (token.kind(), token.text().to_owned()))
      .collect::<Vec<(SyntaxKind, String)>>();

    (tokens == assembly.tokens).then_some(assembly)
  }

  fn interleave<'b>(
    base: &[Piece],
    changed: &'b [Piece],
    inserted: &'b [Piece],
  ) -> Option<Vec<&'b Piece>> {
    if base.len() != changed.len() || inserted.len() < base.len() {
      return None;
    }

    let mut pieces = Vec::new();

    let mut next = 0;

    for piece in inserted {
      if base.get(next).is_some_and(|base| base.key == piece.key) {
        pieces.push(&changed[next]);
        next += 1;
      } else {
        pieces.push(piece);
      }
    }

    (next == base.len()).then_some(pieces)
  }

  fn keys(pieces: &[Piece]) -> Vec<u64> {
    pieces.iter().map(|piece| piece.key).collect()
  }

  fn matches(base: &[u64], other: &[u64]) -> Vec<Option<usize>> {
    let mut matches = vec![None; base.len()];

    for operation in capture_diff_slices(Algorithm::Myers, base, other) {
      let (tag, base_range, other_range) = operation.as_tag_tuple();

      if tag == DiffTag::Equal {
        for (base, other) in base_range.zip(other_range) {
          matches[base] = Some(other);
        }
      }
    }

    matches
  }

  #[must_use]
  pub fn merge(&self, base: &str, ours: &str, theirs: &str) -> Merge {
    let plain = Self {
      language: self.language,
      preserve: false,
    };

    let assembly = self
      .assemble(base, ours, theirs)
      .or_else(|| plain.assemble(base, ours, theirs));

    let key = |text: &str| {
      Differ::new(self.language)
        .key(&NodeOrToken::Node(self.language.parse(text).syntax()))
    };

    match assembly {
      Some(assembly) => Merge {
        conflicts: assembly.conflicts,
        text: assembly.text,
      },
      None if key(ours) == key(base) => Merge {
        conflicts: 0,
        text: theirs.into(),
      },
      None if key(theirs) == key(base) => Merge {
        conflicts: 0,
        text: ours.into(),
      },
      None => Merge {
        conflicts: 1,
        text: format!(
          "<<<<<<< ours\n{ours}\n=======\n{theirs}\n>>>>>>> theirs\n"
        ),
      },
    }
  }

  #[must_use]
  pub fn new(language: &'a Language) -> Self {
    Self {
      language,
      preserve: true,
    }
  }

  fn nodes(
    &self,
    base: &SyntaxNode,
    ours: &SyntaxNode,
    theirs: &SyntaxNode,
    start: bool,
  ) -> Option<Assembly> {
    let (base, _) = self.pieces(base);

    let (ours, trailing) = self.pieces(ours);

    let (theirs, _) = self.pieces(theirs);

    let mut assembly = Assembly::default();

    for region in Self::regions(&base, &ours, &theirs) {
      match region {
        Region::Stable { ours: index } => {
          let piece = &ours[index];
          assembly.push(self.language, &piece.leading, &piece.element);
        }
        Region::Changed {
          base: base_range,
          ours: ours_range,
          theirs: theirs_range,
        } => {
          let start = assembly.line_start(
            start,
            ours
              .get(ours_range.start)
              .map(|piece| piece.leading.as_str()),
          );

          self.resolve(
            &base[base_range],
            &ours[ours_range],
            &theirs[theirs_range],
            start,
            &mut assembly,
          )?;
        }
      }
    }

    assembly.append(&trailing);

    Some(assembly)
  }

  fn pieces(&self, node: &SyntaxNode) -> (Vec<Piece>, String) {
    let differ = Differ::new(self.language);

    let mut pieces = Vec::new();

    let mut leading = String::new();

    for element in node.children_with_tokens() {
      if self.language.trivia(element.kind()) {
        leading.push_str(&element.to_string());
        continue;
      }

      pieces.push(Piece {
        key: differ.key(&element),
        element,
        leading: mem::take(&mut leading),
      });
    }

    (pieces, leading)
  }

  fn regions(base: &[Piece], ours: &[Piece], theirs: &[Piece]) -> Vec<Region> {
    let base_keys = Self::keys(base);

    let ours_matches = Self::matches(&base_keys, &Self::keys(ours));

    let theirs_matches = Self::matches(&base_keys, &Self::keys(theirs));

    let stable = ours_matches
      .iter()
      .zip(&theirs_matches)
      .enumerate()
      .filter_map(|(base, (ours, theirs))| Some((base, (*ours)?, (*theirs)?)))
      .chain([(base.len(), ours.len(), theirs.len())]);

    let mut regions = Vec::new();

    let mut start = (0, 0, 0);

    for (base_index, ours_index, theirs_index) in stable {
      if (base_index, ours_index, theirs_index) != start {
        regions.push(Region::Changed {
          base: start.0..base_index,
          ours: start.1..ours_index,
          theirs: start.2..theirs_index,
        });
      }

      if base_index < base.len() {
        regions.push(Region::Stable { ours: ours_index });
      }

      start = (base_index + 1, ours_index + 1, theirs_index + 1);
    }

    regions
  }

  fn resolve(
    &self,
    base: &[Piece],
    ours: &[Piece],
    theirs: &[Piece],
    start: bool,
    assembly: &mut Assembly,
  ) -> Option<()> {
    let base_keys = Self::keys(base);

    let ours_keys = Self::keys(ours);

    let theirs_keys = Self::keys(theirs);

    if ours_keys == theirs_keys {
      self.take(ours.iter(), assembly);
      return Some(());
    }

    if Self::aligned(base, ours, theirs) {
      return self.zip(base, ours, theirs, start, assembly);
    }

    if self.preserve && ours_keys == base_keys && ours.len() == theirs.len() {
      for (ours, theirs) in ours.iter().zip(theirs) {
        assembly.push(self.language, &ours.leading, &theirs.element);
      }

      return Some(());
    }

    if ours_keys == base_keys {
      self.take(theirs.iter(), assembly);
    } else if theirs_keys == base_keys {
      self.take(ours.iter(), assembly);
    } else if base.is_empty() {
      self.take(ours.iter().chain(theirs), assembly);
    } else if let Some(pieces) = Self::interleave(base, ours, theirs)
      .or_else(|| Self::interleave(base, theirs, ours))
    {
      self.take(pieces.into_iter(), assembly);
    } else if start {
      assembly.conflict(ours, theirs);
    } else {
      return None;
    }

    Some(())
  }

  fn take<'b>(
    &self,
    pieces: impl Iterator<Item = &'b Piece>,
    assembly: &mut Assembly,
  ) {
    for piece in pieces {
      assembly.push(self.language, &piece.leading, &piece.element);
    }
  }

  fn zip(
    &self,
    base: &[Piece],
    ours: &[Piece],
    theirs: &[Piece],
    start: bool,
    assembly: &mut Assembly,
  ) -> Option<()> {
    for ((base, ours), theirs) in base.iter().zip(ours).zip(theirs) {
      let (
        NodeOrToken::Node(base_node),
        NodeOrToken::Node(ours_node),
        NodeOrToken::Node(theirs_node),
      ) = (&base.element, &ours.element, &theirs.element)
      else {
        continue;
      };

      let line_start = assembly.line_start(start, Some(&ours.leading));

      if let Some(merged) =
        self.nodes(base_node, ours_node, theirs_node, line_start)
      {
        assembly.extend(&ours.leading, merged);
        continue;
      }

      if !line_start {
        return None;
      }

      assembly.conflict(slice::from_ref(ours), slice::from_ref(theirs));
    }

    Some(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn merge() {
    #[track_caller]
    fn case(
      base: &str,
      ours: &str,
      theirs: &str,
      text: &str,
      conflicts: usize,
    ) {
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
        Merger::new(&language).merge(base, ours, theirs),
        Merge {
          conflicts,
          text: text.into(),
        },
      );
    }

    case("let a = b;", "let a = c;", "let d = b;", "let d = c;", 0);
    case(
      "let a = b;",
      "let a = b; let c = d;",
      "let a = b; let e = f;",
      "let a = b; let c = d; let e = f;",
      0,
    );
    case(
      "let a = b;",
      "let  a =\n  b;",
      "let a = c;",
      "let  a =\n  c;",
      0,
    );
    case(
      "let a = b;\n",
      "let a = c;\n",
      "let a = b;\nlet d = e;\n",
      "let a = c;\nlet d = e;\n",
      0,
    );
    case(
      "let a = b;\nlet c = d;\n",
      "let a = e;\nlet c = d;\n",
      "let a = f;\nlet c = d;\n",
      "<<<<<<< ours\nlet a = e;\n=======\nlet a = f;\n>>>>>>> theirs\nlet c = d;\n",
      1,
    );
  }
}
