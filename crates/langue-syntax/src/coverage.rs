use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Coverage {
  hits: Vec<bool>,
}

impl Coverage {
  #[must_use]
  pub fn covered(&self) -> usize {
    self.hits.iter().filter(|hit| **hit).count()
  }

  pub(crate) fn covers(&self, point: usize) -> bool {
    self.hits.get(point).copied().unwrap_or_default()
  }

  #[must_use]
  pub fn new(language: &Language) -> Self {
    Self {
      hits: vec![false; language.points.len()],
    }
  }

  pub fn record(&mut self, language: &Language, text: &str) {
    let hits = mem::take(&mut self.hits);

    let (_, hits) = Interpreter::parse(
      language,
      text,
      language.lex(text),
      language.entry,
      hits,
    );

    self.hits = hits;
  }

  #[must_use]
  pub fn total(&self) -> usize {
    self.hits.len()
  }

  pub fn uncovered<'a>(
    &'a self,
    language: &'a Language,
  ) -> impl Iterator<Item = &'a Point> {
    language
      .points
      .iter()
      .zip(&self.hits)
      .filter(|(_, hit)| !**hit)
      .map(|(point, _)| point)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  fn uncovered<'a>(
    coverage: &'a Coverage,
    language: &'a Language,
    grammar: &'a str,
  ) -> Vec<(PointKind, &'a str, &'a str)> {
    coverage
      .uncovered(language)
      .map(|point| {
        (
          point.kind,
          point.rule.as_str(),
          &grammar[point.range.clone()],
        )
      })
      .collect()
  }

  #[test]
  fn record() {
    let grammar = r"
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = /\s+/;
      Baz = Qux*;
      Qux = Quux: bar ('(' bar? ')')? | Corge: '[' (bar | Grault) ']';
      Grault = '!';
      Garply = bar;
      Expr =
        | Neg: '-' Expr @prec(2, prefix)
        | Add: Expr '+' Expr @prec(1, left)
        | Atom: bar;
    ";

    let language = grammar.parse::<Language>().unwrap();

    let mut coverage = Coverage::new(&language);

    assert_eq!(coverage.total(), 13);

    coverage.record(&language, "a b(c)");

    assert_eq!(
      uncovered(&coverage, &language, grammar),
      [
        (
          PointKind::Alternative,
          "Qux",
          "Corge: '[' (bar | Grault) ']'"
        ),
        (PointKind::Choice, "Qux", "bar"),
        (PointKind::Choice, "Qux", "Grault"),
        (PointKind::Rule, "Grault", "Grault"),
        (PointKind::Rule, "Garply", "Garply"),
        (PointKind::Operator, "Expr", "Neg: '-' Expr"),
        (PointKind::Operator, "Expr", "Add: Expr '+' Expr"),
        (PointKind::Alternative, "Expr", "Atom: bar"),
      ],
    );

    coverage.record(&language, "[!]");

    assert_eq!(
      uncovered(&coverage, &language, grammar),
      [
        (PointKind::Choice, "Qux", "bar"),
        (PointKind::Rule, "Garply", "Garply"),
        (PointKind::Operator, "Expr", "Neg: '-' Expr"),
        (PointKind::Operator, "Expr", "Add: Expr '+' Expr"),
        (PointKind::Alternative, "Expr", "Atom: bar"),
      ],
    );

    assert_eq!(coverage.covered(), 8);
  }
}
