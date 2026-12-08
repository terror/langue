use super::*;

pub(crate) struct Rewriter<'a> {
  pub(crate) brackets: &'a [(String, String)],
  pub(crate) holes: Vec<Lexeme>,
  pub(crate) language: &'a Language,
  pub(crate) matches: Vec<Match>,
  pub(crate) replacement: &'a str,
  pub(crate) text: &'a str,
}

impl Rewriter<'_> {
  pub(crate) fn build(
    &self,
    brackets: &[Vec<Option<usize>>],
  ) -> (Rewrite, Vec<Vec<Option<Range<usize>>>>) {
    let mut rewrite = Rewrite::default();

    let mut nodes = Vec::new();

    let mut position = 0;

    for (found, brackets) in self.matches.iter().zip(brackets) {
      rewrite.push(
        &self.text[position..found.range.start],
        position..found.range.start,
        Origin::Text,
      );

      position = found.range.end;

      nodes.push(self.substitute(&mut rewrite, found, brackets));
    }

    rewrite.push(
      &self.text[position..],
      position..self.text.len(),
      Origin::Text,
    );

    (rewrite, nodes)
  }

  fn close(&self, bracket: Option<usize>) -> &str {
    bracket.map_or("", |bracket| &self.brackets[bracket].1)
  }

  fn exposed(&self, parse: &Parse, node: Option<&Range<usize>>) -> bool {
    !self.brackets.is_empty()
      && node
        .is_some_and(|node| !Search::node(self.language, parse, node.clone()))
  }

  fn open(&self, bracket: Option<usize>) -> &str {
    bracket.map_or("", |bracket| &self.brackets[bracket].0)
  }

  pub(crate) fn parenthesize(&self) -> (Rewrite, Parse) {
    let mut brackets = self.unbracketed();

    let (rewrite, nodes) = self.build(&brackets);

    let parse = self.language.parse(&rewrite.output);

    let outer = nodes
      .iter()
      .map(|nodes| self.exposed(&parse, nodes[0].as_ref()))
      .collect::<Vec<bool>>();

    let mut captures = false;

    for (brackets, nodes) in brackets.iter_mut().zip(&nodes) {
      for (bracket, node) in brackets.iter_mut().zip(nodes).skip(1) {
        if self.exposed(&parse, node.as_ref()) {
          *bracket = Some(0);
          captures = true;
        }
      }
    }

    let (rewrite, nodes, parse) = if captures {
      self.settle(&mut brackets)
    } else {
      (rewrite, nodes, parse)
    };

    let mut replacements = false;

    for ((brackets, nodes), outer) in brackets.iter_mut().zip(&nodes).zip(outer)
    {
      if outer && self.exposed(&parse, nodes[0].as_ref()) {
        brackets[0] = Some(0);
        replacements = true;
      }
    }

    if !replacements {
      return (rewrite, parse);
    }

    let (rewrite, _, parse) = self.settle(&mut brackets);

    (rewrite, parse)
  }

  fn settle(
    &self,
    brackets: &mut [Vec<Option<usize>>],
  ) -> (Rewrite, Vec<Vec<Option<Range<usize>>>>, Parse) {
    loop {
      let (rewrite, nodes) = self.build(brackets);

      let parse = self.language.parse(&rewrite.output);

      let mut settled = true;

      for (brackets, nodes) in brackets.iter_mut().zip(&nodes) {
        for (bracket, node) in brackets.iter_mut().zip(nodes) {
          let (Some(pair), Some(node)) = (*bracket, node) else {
            continue;
          };

          if Search::node(self.language, &parse, node.clone()) {
            continue;
          }

          *bracket = Some(pair + 1).filter(|pair| *pair < self.brackets.len());

          settled = false;
        }
      }

      if settled {
        return (rewrite, nodes, parse);
      }
    }
  }

  fn substitute(
    &self,
    rewrite: &mut Rewrite,
    found: &Match,
    brackets: &[Option<usize>],
  ) -> Vec<Option<Range<usize>>> {
    let start = rewrite.output.len();

    rewrite.push(
      self.open(brackets[0]),
      found.range.clone(),
      Origin::Template,
    );

    let mut nodes = vec![None];

    let mut offset = 0;

    for (Lexeme { kind, range }, bracket) in
      self.holes.iter().zip(&brackets[1..])
    {
      let hole = &self.replacement[range.clone()];

      let Some(binding) = found.bindings.get(Search::name(hole)).cloned()
      else {
        nodes.push(None);
        continue;
      };

      rewrite.push(
        &self.replacement[offset..range.start],
        found.range.clone(),
        Origin::Template,
      );

      let capture = rewrite.output.len();

      rewrite.push(self.open(*bracket), found.range.clone(), Origin::Template);

      rewrite.push(
        &self.text[binding.clone()],
        binding.clone(),
        Origin::Capture,
      );

      rewrite.push(self.close(*bracket), found.range.clone(), Origin::Template);

      nodes.push(
        (*kind != SyntaxKind::ELLIPSIS && !binding.is_empty())
          .then_some(capture..rewrite.output.len()),
      );

      offset = range.end;
    }

    rewrite.push(
      &self.replacement[offset..],
      found.range.clone(),
      Origin::Template,
    );

    rewrite.push(
      self.close(brackets[0]),
      found.range.clone(),
      Origin::Template,
    );

    nodes[0] = Some(start..rewrite.output.len());

    nodes
  }

  pub(crate) fn unbracketed(&self) -> Vec<Vec<Option<usize>>> {
    vec![vec![None; self.holes.len() + 1]; self.matches.len()]
  }
}
