use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Parse {
  pub bindings: Vec<(usize, Binding)>,
  pub completion_bindings: Vec<Binding>,
  pub completions: BTreeSet<SyntaxKind>,
  pub errors: Vec<Diagnostic>,
  pub green: GreenNode,
  pub labels: Vec<(String, Range<usize>)>,
  pub lexemes: Vec<Lexeme>,
  pub lookahead: Vec<usize>,
  pub(crate) site: Option<usize>,
  pub types: Vec<Range<usize>>,
}

impl Parse {
  #[must_use]
  pub fn binding(&self, offset: usize) -> Option<&Binding> {
    let index = self
      .bindings
      .binary_search_by_key(&offset, |(offset, _)| *offset)
      .ok()?;

    Some(&self.bindings[index].1)
  }

  pub(crate) fn relex(
    &self,
    edit: &Edit,
    lexemes: &[Lexeme],
    text: &str,
  ) -> Option<Self> {
    self
      .lexemes
      .iter()
      .filter(|lexeme| {
        !lexeme.range.is_empty()
          && lexeme.range.start <= edit.range.start
          && edit.range.end <= lexeme.range.end
      })
      .find_map(|lexeme| self.relex_lexeme(lexeme, edit, lexemes, text))
  }

  fn relex_lexeme(
    &self,
    lexeme: &Lexeme,
    edit: &Edit,
    lexemes: &[Lexeme],
    text: &str,
  ) -> Option<Self> {
    let end = lexeme.range.end + edit.text.len() - edit.range.len();

    let shift = |offset: usize| {
      if offset < lexeme.range.end {
        offset
      } else {
        offset - lexeme.range.end + end
      }
    };

    let unchanged = lexemes.len() == self.lexemes.len()
      && self.lexemes.iter().zip(lexemes).all(|(old, new)| {
        old.kind == new.kind
          && shift(old.range.start) == new.range.start
          && shift(old.range.end) == new.range.end
      });

    if !unchanged || self.errors.iter().any(|error| error.range == lexeme.range)
    {
      return None;
    }

    let token = self
      .syntax()
      .covering_element(TextRange::new(
        TextSize::try_from(lexeme.range.start).ok()?,
        TextSize::try_from(lexeme.range.end).ok()?,
      ))
      .into_token()?;

    Some(Self {
      bindings: self
        .bindings
        .iter()
        .map(|(offset, binding)| (shift(*offset), binding.clone()))
        .collect(),
      errors: self
        .errors
        .iter()
        .map(|error| Diagnostic {
          range: shift(error.range.start)..shift(error.range.end),
          ..error.clone()
        })
        .collect(),
      completion_bindings: self.completion_bindings.clone(),
      completions: self.completions.clone(),
      green: token.replace_with(GreenToken::new(
        token.kind().into(),
        &text[lexeme.range.start..end],
      )),
      labels: self
        .labels
        .iter()
        .map(|(name, range)| {
          (name.clone(), shift(range.start)..shift(range.end))
        })
        .collect(),
      lexemes: lexemes.to_vec(),
      lookahead: Vec::new(),
      site: self.site,
      types: self
        .types
        .iter()
        .map(|range| shift(range.start)..shift(range.end))
        .collect(),
    })
  }

  #[must_use]
  pub fn syntax(&self) -> SyntaxNode {
    SyntaxNode::new_root(self.green.clone())
  }

  pub fn tokens(&self) -> impl Iterator<Item = (SyntaxKind, &str, usize)> {
    GreenTokens::new(&self.green)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn relex() {
    #[track_caller]
    fn case(text: &str, range: Range<usize>, replacement: &str, relexed: bool) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        token baz = /[0-9]+/;
        trivia space = /\s+/;
        Qux = (bar @type | baz)*;
      "
      .parse::<Language>()
      .unwrap();

      let parse = language.parse(text);

      let edit = Edit {
        range,
        text: replacement.into(),
      };

      let mut edited = text.to_owned();

      edit.apply(&mut edited);

      assert_eq!(
        parse.relex(&edit, &language.lex(&edited), &edited),
        relexed.then(|| Parse {
          lookahead: Vec::new(),
          ..language.parse(&edited)
        }),
      );
    }

    case("foo 1 )", 1..1, "x", true);
    case("foo 1", 1..2, "1", false);
    case("foo 1", 4..4, "2", true);
    case("foo 1 )", 6..7, "]", false);
  }

  #[test]
  fn tokens() {
    let language = r"
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = / +/;
      Baz = Qux*;
      Qux = bar;
    "
    .parse::<Language>()
    .unwrap();

    assert_eq!(
      language
        .parse("foo bar")
        .tokens()
        .map(|(kind, text, start)| (language.name(kind), text, start))
        .collect::<Vec<(&str, &str, usize)>>(),
      [("bar", "foo", 0), ("space", " ", 3), ("bar", "bar", 4)],
    );
  }
}
