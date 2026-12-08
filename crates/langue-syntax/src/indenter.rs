use super::*;

const CLOSERS: [char; 3] = [')', ']', '}'];

const OPENERS: [char; 3] = ['(', '[', '{'];

const TAB: usize = 8;

pub(crate) struct Indenter<'a> {
  brackets: usize,
  indents: Vec<(usize, usize)>,
  language: &'a Language,
  lexemes: Vec<Lexeme>,
  line: Line,
  mismatch: bool,
  modes: usize,
  text: &'a str,
}

impl<'a> Indenter<'a> {
  fn column(&self, lexemes: &[Lexeme]) -> (usize, usize) {
    let Some(lexeme) = lexemes
      .iter()
      .find(|lexeme| !self.language.trivia(lexeme.kind))
    else {
      return (0, 0);
    };

    let start = lexeme.range.start;

    let line = self.text[..start]
      .rfind('\n')
      .map_or(0, |newline| newline + 1);

    self.text[line..start].chars().fold(
      (0, 0),
      |(column, alternate), character| match character {
        '\t' => (column / TAB * TAB + TAB, alternate + 1),
        '\x0c' => (0, 0),
        _ => (column + 1, alternate + 1),
      },
    )
  }

  fn consistent(&self, (column, alternate): (usize, usize)) -> bool {
    let (current, outer) = self.current();

    if column > current {
      return alternate > outer;
    }

    self
      .indents
      .iter()
      .find(|(indent, _)| *indent == column)
      .is_none_or(|(_, level)| *level == alternate)
  }

  fn current(&self) -> (usize, usize) {
    self.indents.last().copied().unwrap_or_default()
  }

  fn dedent(&mut self, column: (usize, usize), position: usize) {
    while column.0 < self.current().0 {
      let outer = self.indents[self.indents.len() - 2].0;

      if outer < column.0 && self.language.layouts.contains_key(&Layout::Dedent)
      {
        if let Some(current) = self.indents.last_mut() {
          *current = column;
        }

        self.mismatch = true;

        return;
      }

      self.indents.pop();
      self.emit(Layout::Dedent, position);
    }
  }

  fn emit(&mut self, layout: Layout, position: usize) {
    if let Some(kind) = self.language.layouts.get(&layout) {
      self.lexemes.push(Lexeme {
        kind: *kind,
        range: position..position,
      });
    }
  }

  fn ends_line(&self, lexeme: &Lexeme) -> bool {
    let text = &self.text[lexeme.range.clone()];

    self.line == Line::Content
      && self.brackets == 0
      && self.modes == 0
      && self.language.trivia(lexeme.kind)
      && text.contains('\n')
      && text.chars().all(char::is_whitespace)
  }

  fn finish(mut self) -> Vec<Lexeme> {
    let end = self.text.len();

    if self.line == Line::Content {
      self.emit(Layout::Newline, end);
    }

    self.dedent((0, 0), end);

    self.lexemes
  }

  fn indent(&mut self, column: (usize, usize), position: usize) {
    if column.0 > self.current().0 {
      self.indents.push(column);
      self.emit(Layout::Indent, position);
    }
  }

  pub(crate) fn layout(
    language: &'a Language,
    text: &'a str,
    lexemes: &[Lexeme],
  ) -> Vec<Lexeme> {
    let mut indenter = Self {
      brackets: 0,
      indents: vec![(0, 0)],
      language,
      lexemes: Vec::with_capacity(lexemes.len()),
      line: Line::Start,
      mismatch: false,
      modes: 0,
      text,
    };

    for (index, lexeme) in lexemes.iter().enumerate() {
      indenter.lexeme(lexeme, &lexemes[index..]);
    }

    indenter.finish()
  }

  fn lexeme(&mut self, lexeme: &Lexeme, rest: &[Lexeme]) {
    if self.ends_line(lexeme) {
      let column = self.column(rest);
      self.emit(Layout::Newline, lexeme.range.start);
      self.dedent(column, lexeme.range.start);

      if !self.consistent(column) {
        self.lexemes.push(Lexeme {
          kind: SyntaxKind::ERROR_TOKEN,
          range: lexeme.range.start..lexeme.range.start,
        });
      }

      self.line = Line::Start;
    } else if !self.language.trivia(lexeme.kind) {
      if self.line == Line::Start {
        if self.mismatch {
          self.mismatch = false;
          self.lexemes.push(Lexeme {
            kind: SyntaxKind::ERROR_TOKEN,
            range: lexeme.range.start..lexeme.range.start,
          });
        }

        self.indent(self.column(rest), lexeme.range.start);
      }

      self.line = Line::Content;
      self.nest(lexeme);
    }

    match self.language.modes.action(lexeme.kind) {
      Some(Action::Pop) => self.modes = self.modes.saturating_sub(1),
      Some(Action::Push(_)) => self.modes += 1,
      None => {}
    }

    self.lexemes.push(lexeme.clone());
  }

  fn nest(&mut self, lexeme: &Lexeme) {
    if self.modes > 0 {
      return;
    }

    let text = &self.text[lexeme.range.clone()];

    if text.ends_with(OPENERS) {
      self.brackets += 1;
    } else if text.starts_with(CLOSERS) {
      self.brackets = self.brackets.saturating_sub(1);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn layout() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = r"
        grammar foo;
        mode bar;
        layout indent: indent;
        layout dedent: dedent;
        layout newline: newline;
        token baz = /[a-z]+/;
        token open = /</ @push(bar);
        token close = />/ @mode(bar) @pop;
        token qux = /[^>]+/ @mode(bar);
        trivia space = /\s+/;
        Quux = (baz | open qux close | '(' | ')' | indent | dedent | newline)*;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        language
          .lex(text)
          .iter()
          .filter(|lexeme| !language.trivia(lexeme.kind))
          .map(|lexeme| {
            format!(
              "{}@{}..{}",
              language.name(lexeme.kind),
              lexeme.range.start,
              lexeme.range.end,
            )
          })
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case(
      "a\n  b",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@4..4",
        "baz@4..5",
        "newline@5..5",
        "dedent@5..5",
      ],
    );

    case(
      "a\n\n  b\nc\n",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@5..5",
        "baz@5..6",
        "newline@6..6",
        "dedent@6..6",
        "baz@7..8",
        "newline@8..8",
      ],
    );

    case(
      "a\n    b\n  c",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@6..6",
        "baz@6..7",
        "newline@7..7",
        "ERROR_TOKEN@10..10",
        "baz@10..11",
        "newline@11..11",
        "dedent@11..11",
      ],
    );

    case(
      "a\n\x0c  b",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@5..5",
        "baz@5..6",
        "newline@6..6",
        "dedent@6..6",
      ],
    );

    case(
      "(a\nb)\nc",
      &[
        "'('@0..1",
        "baz@1..2",
        "baz@3..4",
        "')'@4..5",
        "newline@5..5",
        "baz@6..7",
        "newline@7..7",
      ],
    );

    case(
      "<a\nb>\nc",
      &[
        "open@0..1",
        "qux@1..4",
        "close@4..5",
        "newline@5..5",
        "baz@6..7",
        "newline@7..7",
      ],
    );
  }
}
