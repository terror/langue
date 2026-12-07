use super::*;

pub(crate) struct Printer<'a> {
  language: &'a Language,
}

impl<'a> Printer<'a> {
  pub(crate) fn format(
    language: &'a Language,
    text: &str,
  ) -> Result<String, Vec<Diagnostic>> {
    let parse = language.parse(text);

    if !parse.errors.is_empty() {
      return Err(parse.errors);
    }

    let printer = Self { language };

    let root = parse.syntax();

    let regions = printer.regions(&root);

    let mut output = String::new();

    let mut indents = HashMap::<usize, usize>::new();

    let mut newlines = 0;

    let mut space = false;

    for token in root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      let contents = token.text();

      if printer.whitespace(token.kind(), contents) {
        newlines += contents.matches('\n').count();
        space = true;
        continue;
      }

      if newlines > 0 && !output.is_empty() {
        output.push_str(if newlines > 1 { "\n\n" } else { "\n" });

        let start = usize::from(token.text_range().start());

        let line = Self::line(text, start);

        let indent = match token.parent() {
          Some(parent) if usize::from(parent.text_range().start()) < start => {
            let parent = Self::line(text, parent.text_range().start().into());

            indents
              .get(&parent)
              .copied()
              .unwrap_or_else(|| Self::indentation(text, parent))
              + (start - line).saturating_sub(Self::indentation(text, parent))
          }
          _ => {
            regions
              .iter()
              .filter(|region| region.contains(&start))
              .count()
              * 2
          }
        };

        indents.insert(line, indent);

        output.extend(iter::repeat_n(' ', indent));
      } else if space
        && !output.is_empty()
        && !output.ends_with(char::is_whitespace)
        && !contents.starts_with(char::is_whitespace)
      {
        output.push(' ');
      }

      output.push_str(contents);

      newlines = 0;
      space = false;
    }

    if newlines > 0 && !output.is_empty() {
      output.push('\n');
    }

    if printer.significant(text) != printer.significant(&output)
      || !language.parse(&output).errors.is_empty()
    {
      return Err(vec![Diagnostic::new(
        "formatting would change the meaning of the text",
        0..0,
      )]);
    }

    Ok(output)
  }

  fn indentation(text: &str, line: usize) -> usize {
    text[line..].len() - text[line..].trim_start_matches([' ', '\t']).len()
  }

  fn line(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |newline| newline + 1)
  }

  fn regions(&self, root: &SyntaxNode) -> Vec<Range<usize>> {
    let mut regions = Vec::new();

    for node in root.descendants() {
      let children = node
        .children_with_tokens()
        .filter(|child| match child {
          NodeOrToken::Node(_) => true,
          NodeOrToken::Token(token) => !self.language.trivia(token.kind()),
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
        NodeOrToken::Token(token) => !self.language.trivia(token.kind()),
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

  fn significant<'t>(&self, text: &'t str) -> Vec<(SyntaxKind, &'t str)> {
    self
      .language
      .lex(text)
      .into_iter()
      .map(|lexeme| (lexeme.kind, &text[lexeme.range]))
      .filter(|(kind, text)| !self.whitespace(*kind, text))
      .collect()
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
        trivia space = /\s+/;
        Items = Item*;
        Item =
          | Group: '{' Items '}'
          | Block: 'do' Items 'end'
          | Name: name;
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
    case(
      "{",
      Err(vec![Diagnostic::new(
        "expected `'}'`, found end of file",
        1..1,
      )]),
    );
  }
}
