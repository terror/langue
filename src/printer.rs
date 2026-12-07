use super::*;

pub(crate) struct Printer<'a> {
  ends: Vec<usize>,
  gap: Gap,
  indents: HashMap<usize, usize>,
  language: &'a Language,
  output: String,
  starts: Vec<usize>,
  text: &'a str,
}

impl<'a> Printer<'a> {
  fn finish(mut self, lexemes: &[Lexeme]) -> Result<String, Vec<Diagnostic>> {
    if matches!(self.gap, Gap::Lines(_)) && !self.output.is_empty() {
      self.output.push('\n');
    }

    let formatted = self.language.parse(&self.output);

    if self.significant(self.text, lexemes)
      != self.significant(&self.output, &formatted.lexemes)
      || !formatted.errors.is_empty()
    {
      return Err(vec![Diagnostic::new(
        "formatting would change the meaning of the text",
        0..0,
      )]);
    }

    Ok(self.output)
  }

  pub(crate) fn format(
    language: &'a Language,
    text: &'a str,
  ) -> Result<String, Vec<Diagnostic>> {
    let parse = language.parse(text);

    if !parse.errors.is_empty() {
      return Err(parse.errors);
    }

    let root = parse.syntax();

    let regions = Self::regions(language, &root);

    let mut starts = regions
      .iter()
      .map(|region| region.start)
      .collect::<Vec<usize>>();

    starts.sort_unstable();

    let mut ends = regions
      .iter()
      .map(|region| region.end)
      .collect::<Vec<usize>>();

    ends.sort_unstable();

    let mut printer = Self {
      ends,
      gap: Gap::None,
      indents: HashMap::new(),
      language,
      output: String::new(),
      starts,
      text,
    };

    for token in root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      printer.token(&token);
    }

    printer.finish(&parse.lexemes)
  }

  fn indent(&mut self, token: &SyntaxToken) -> usize {
    let start = usize::from(token.text_range().start());

    let indent = match token.parent() {
      Some(parent) if usize::from(parent.text_range().start()) < start => {
        let parent = Self::line(self.text, parent.text_range().start().into());

        let indentation = Self::indentation(self.text, parent);

        self.indents.get(&parent).copied().unwrap_or(indentation)
          + (start - Self::line(self.text, start)).saturating_sub(indentation)
      }
      _ => {
        let opened = self.starts.partition_point(|region| *region <= start);

        let closed = self.ends.partition_point(|region| *region <= start);

        (opened - closed) * 2
      }
    };

    self.indents.insert(Self::line(self.text, start), indent);

    indent
  }

  fn indentation(text: &str, line: usize) -> usize {
    text[line..].len() - text[line..].trim_start_matches([' ', '\t']).len()
  }

  fn line(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |newline| newline + 1)
  }

  fn regions(language: &Language, root: &SyntaxNode) -> Vec<Range<usize>> {
    let mut regions = Vec::new();

    for node in root.descendants() {
      let children = node
        .children_with_tokens()
        .filter(|child| match child {
          NodeOrToken::Node(_) => true,
          NodeOrToken::Token(token) => !language.trivia(token.kind()),
        })
        .collect::<Vec<SyntaxElement>>();

      let mut opens = Vec::<SyntaxToken>::new();

      for child in &children {
        let NodeOrToken::Token(token) = child else {
          continue;
        };

        let open = match token.text() {
          ")" => "(",
          "]" => "[",
          "}" => "{",
          "(" | "[" | "{" => {
            opens.push(token.clone());
            continue;
          }
          _ => continue,
        };

        if opens.last().is_some_and(|last| last.text() == open)
          && let Some(open) = opens.pop()
        {
          regions.push(
            usize::from(open.text_range().end())
              ..usize::from(token.text_range().start()),
          );
        }
      }

      let previous = iter::successors(
        node.prev_sibling_or_token(),
        SyntaxElement::prev_sibling_or_token,
      )
      .find(|sibling| match sibling {
        NodeOrToken::Node(_) => true,
        NodeOrToken::Token(token) => !language.trivia(token.kind()),
      });

      if !children.is_empty()
        && children.iter().all(|child| child.as_node().is_some())
        && let Some(NodeOrToken::Token(previous)) = previous
        && !matches!(previous.text(), "(" | "[" | "{")
      {
        let range = node.text_range();
        regions.push(usize::from(range.start())..usize::from(range.end()));
      }
    }

    regions
  }

  fn significant<'t>(
    &self,
    text: &'t str,
    lexemes: &[Lexeme],
  ) -> Vec<(SyntaxKind, &'t str)> {
    lexemes
      .iter()
      .map(|lexeme| (lexeme.kind, &text[lexeme.range.clone()]))
      .filter(|(kind, text)| !self.whitespace(*kind, text))
      .collect()
  }

  fn token(&mut self, token: &SyntaxToken) {
    let contents = token.text();

    if self.whitespace(token.kind(), contents) {
      self.gap = self.gap.whitespace(contents.matches('\n').count());
      return;
    }

    match self.gap {
      Gap::Lines(lines) if !self.output.is_empty() => {
        self.output.push_str(if lines > 1 { "\n\n" } else { "\n" });
        let indent = self.indent(token);
        self.output.extend(iter::repeat_n(' ', indent));
      }
      Gap::Space
        if !self.output.is_empty()
          && !self.output.ends_with(char::is_whitespace)
          && !contents.starts_with(char::is_whitespace) =>
      {
        self.output.push(' ');
      }
      Gap::Lines(_) | Gap::None | Gap::Space => {}
    }

    self.output.push_str(contents);

    self.gap = Gap::None;
  }

  fn whitespace(&self, kind: SyntaxKind, text: &str) -> bool {
    self.language.trivia(kind) && text.chars().all(char::is_whitespace)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn format() {
    #[track_caller]
    fn case(text: &str, expected: Result<&str, Vec<Diagnostic>>) {
      let language = r"
        grammar foo;
        token name = /[a-z]+/;
        token phrase = /<[a-z]+( [a-z]+)*/;
        trivia space = /\s+/;
        Items = Item*;
        Item =
          | Group: '{' Items '}'
          | List: '[' Items ']'
          | Block: 'do' Items 'end'
          | Name: name
          | Phrase: phrase;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        Printer::format(&language, text),
        expected.map(str::to_owned)
      );
    }

    case("a   b", Ok("a b"));
    case("a  \nb", Ok("a\nb"));
    case("a\n\n\n\nb\n", Ok("a\n\nb\n"));
    case("{\na\n}", Ok("{\n  a\n}"));
    case("{\n{\na\n}\n}", Ok("{\n  {\n    a\n  }\n}"));
    case("do\na\nend", Ok("do\n  a\nend"));
    case("[\na\n]", Ok("[\n  a\n]"));
    case(
      "<a  b",
      Err(vec![Diagnostic::new(
        "formatting would change the meaning of the text",
        0..0,
      )]),
    );
    case(
      "{",
      Err(vec![Diagnostic::new(
        "expected `'}'`, found end of file",
        1..1,
      )]),
    );
  }
}
