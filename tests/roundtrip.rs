use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Violation {
  Editor,
  Idempotence,
  Quote,
  Reparse,
  Shape,
  Tokens,
}

fn column(text: &str, node: &SyntaxNode) -> usize {
  let start = usize::from(node.text_range().start());

  start - text[..start].rfind('\n').map_or(0, |newline| newline + 1)
}

fn construction(language: &Language, text: &str) -> Option<Violation> {
  let parse = language.parse(text);

  if !parse.errors.is_empty() {
    return None;
  }

  let root = parse.syntax();

  let layout = parse
    .lexemes
    .iter()
    .any(|lexeme| language.layout(lexeme.kind).is_some());

  for node in root.descendants().skip(1).take(64) {
    let kind = node.kind();

    let quote = |template: &str, splices: &[(String, String)]| {
      let splices = splices
        .iter()
        .map(|(name, text)| (name.as_str(), text.clone()))
        .collect::<Vec<(&str, String)>>();

      language.quote(template, &splices, |node| {
        (node.kind() == kind).then_some(node)
      })
    };

    let indentation = if layout { indentation(text, &node) } else { "" };

    let Some(literal) =
      quote(&dedent(language, &node.to_string(), indentation), &[])
    else {
      if standalone(language, &parse, &node) {
        return Some(Violation::Quote);
      }

      continue;
    };

    if !aligned(language, &node.to_string(), indentation) {
      continue;
    }

    if !identity(language, &root, &node, indentation) {
      return Some(Violation::Editor);
    }

    let template = dedent(language, &template(&node), indentation);

    let children = node.children().collect::<Vec<SyntaxNode>>();

    let splices = children
      .iter()
      .enumerate()
      .map(|(index, child)| {
        (
          format!("c{index}"),
          dedent(language, &child.to_string(), indentation),
        )
      })
      .collect::<Vec<(String, String)>>();

    if quote(&template, &splices).is_none_or(|quoted| {
      shape(language, &quoted) != shape(language, &node)
        || shape(language, &literal) != shape(language, &node)
    }) {
      return Some(Violation::Quote);
    }

    for (index, child) in children.iter().enumerate() {
      let Some(replacement) = root.descendants().find(|other| {
        other.kind() == child.kind()
          && other.text() != child.text()
          && (!other.to_string().contains('\n')
            || column(text, other) == column(text, child))
      }) else {
        continue;
      };

      let mut splices = splices.clone();

      splices[index].1 =
        dedent(language, &splice(child, &replacement), indentation);

      let Some(quoted) = quote(&template, &splices) else {
        continue;
      };

      let printed = quoted.to_string();

      if quote(&printed, &[]).is_none_or(|reparsed| {
        shape(language, &reparsed) != shape(language, &quoted)
      }) {
        return Some(Violation::Reparse);
      }

      if !edit(language, &root, &node, &quoted) {
        return Some(Violation::Editor);
      }
    }
  }

  None
}

fn aligned(language: &Language, text: &str, indentation: &str) -> bool {
  breaks(language, text).into_iter().all(|end| {
    let line = text[end..].split('\n').next().unwrap_or_default();
    line.trim().is_empty() || line.starts_with(indentation)
  })
}

fn breaks(language: &Language, text: &str) -> Vec<usize> {
  language
    .lex(text)
    .into_iter()
    .filter(|lexeme| language.trivia(lexeme.kind))
    .flat_map(|lexeme| {
      text[lexeme.range.clone()]
        .match_indices('\n')
        .map(move |(offset, _)| lexeme.range.start + offset + 1)
    })
    .collect()
}

fn dedent(language: &Language, text: &str, indentation: &str) -> String {
  let mut dedented = String::new();

  let mut start = 0;

  for end in breaks(language, text) {
    dedented.push_str(&text[start..end]);

    start = if text[end..].starts_with(indentation) {
      end + indentation.len()
    } else {
      end
    };
  }

  dedented.push_str(&text[start..]);

  dedented
}

fn edit(
  language: &Language,
  root: &SyntaxNode,
  node: &SyntaxNode,
  quoted: &SyntaxNode,
) -> bool {
  let printed = quoted.to_string();

  let mut editor = SyntaxEditor::new(root.clone());

  editor.replace(node.clone(), printed.as_str());

  let Some(edits) = editor.finish(language) else {
    return true;
  };

  let mut edited = root.to_string();

  for edit in edits.iter().rev() {
    edit.apply(&mut edited);
  }

  let start = edits[0].range.start;

  let end = start + edits[0].text.len();

  language.parse(&edited).syntax().descendants().any(|other| {
    let range = Range::<usize>::from(other.text_range());
    other.kind() == node.kind()
      && start <= range.start
      && range.start < end
      && shape(language, &other) == shape(language, quoted)
  })
}

fn formatting(language: &Language, text: &str) -> Option<Violation> {
  let Ok(formatted) = format(language, text) else {
    return None;
  };

  if format(language, &formatted).as_ref() != Ok(&formatted) {
    return Some(Violation::Idempotence);
  }

  if tokens(language, text) != tokens(language, &formatted) {
    return Some(Violation::Tokens);
  }

  if shape(language, &language.parse(text).syntax())
    != shape(language, &language.parse(&formatted).syntax())
  {
    return Some(Violation::Shape);
  }

  None
}

fn identity(
  language: &Language,
  root: &SyntaxNode,
  node: &SyntaxNode,
  indentation: &str,
) -> bool {
  let tokens = node
    .descendants_with_tokens()
    .filter_map(NodeOrToken::into_token)
    .filter(|token| !language.trivia(token.kind()))
    .collect::<Vec<SyntaxToken>>();

  let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
    return true;
  };

  let original = root.to_string();

  let text = dedent(
    language,
    &original[usize::from(first.text_range().start())
      ..usize::from(last.text_range().end())],
    indentation,
  );

  let mut editor = SyntaxEditor::new(root.clone());

  editor.replace(node.clone(), text.as_str());

  let Some(edits) = editor.finish(language) else {
    return false;
  };

  let mut edited = root.to_string();

  for edit in edits.iter().rev() {
    edit.apply(&mut edited);
  }

  edited == original
}

fn indentation<'a>(text: &'a str, node: &SyntaxNode) -> &'a str {
  let start = usize::from(node.text_range().start());

  let line =
    &text[text[..start].rfind('\n').map_or(0, |newline| newline + 1)..start];

  &line[..line.len() - line.trim_start().len()]
}

fn respace(language: &Language, rng: &mut fastrand::Rng, text: &str) -> String {
  language
    .parse(text)
    .syntax()
    .descendants_with_tokens()
    .filter_map(NodeOrToken::into_token)
    .map(|token| {
      if language.trivia(token.kind()) && token.text().trim().is_empty() {
        ["", " ", "  ", "\n", "\n\n  "][rng.usize(..5)].to_owned()
      } else {
        token.text().to_owned()
      }
    })
    .collect()
}

pub(crate) fn shape(language: &Language, node: &SyntaxNode) -> Vec<String> {
  node
    .preorder_with_tokens()
    .filter_map(|event| match event {
      WalkEvent::Enter(NodeOrToken::Node(node)) => {
        Some(format!("{:?}(", node.kind()))
      }
      WalkEvent::Enter(NodeOrToken::Token(token))
        if !language.trivia(token.kind()) =>
      {
        Some(format!("{:?}", significant(&token)))
      }
      WalkEvent::Leave(NodeOrToken::Node(_)) => Some(")".into()),
      WalkEvent::Enter(NodeOrToken::Token(_))
      | WalkEvent::Leave(NodeOrToken::Token(_)) => None,
    })
    .collect()
}

fn significant(token: &SyntaxToken) -> (SyntaxKind, &str) {
  let text = token.text();

  if text.trim().is_empty() {
    (token.kind(), "")
  } else {
    (token.kind(), text.trim_end())
  }
}

fn splice(child: &SyntaxNode, replacement: &SyntaxNode) -> String {
  let original = child.to_string();

  let leading = &original[..original.len() - original.trim_start().len()];

  let trailing = &original[original.trim_end().len()..];

  format!("{leading}{}{trailing}", replacement.to_string().trim())
}

fn standalone(language: &Language, parse: &Parse, node: &SyntaxNode) -> bool {
  let range = Range::<usize>::from(node.text_range());

  let context = parse
    .lexemes
    .iter()
    .filter(|lexeme| {
      range.start <= lexeme.range.start && lexeme.range.end <= range.end
    })
    .map(|lexeme| {
      (
        lexeme.kind,
        lexeme.range.start - range.start..lexeme.range.end - range.start,
      )
    })
    .collect::<Vec<(SyntaxKind, Range<usize>)>>();

  let lexemes = language
    .lex(&node.to_string())
    .into_iter()
    .map(|lexeme| (lexeme.kind, lexeme.range))
    .collect::<Vec<(SyntaxKind, Range<usize>)>>();

  context == lexemes
}

fn template(node: &SyntaxNode) -> String {
  let mut template = String::new();

  let mut index = 0;

  for child in node.children_with_tokens() {
    match child {
      NodeOrToken::Node(_) => {
        template.push_str("$c");
        template.push_str(&index.to_string());
        index += 1;
      }
      NodeOrToken::Token(token) => {
        if template.ends_with(|c: char| c.is_alphanumeric())
          && token
            .text()
            .starts_with(|c: char| c.is_alphanumeric() || c == '_')
        {
          template.push(' ');
        }

        template.push_str(token.text());
      }
    }
  }

  template
}

fn tokens(language: &Language, text: &str) -> Vec<(SyntaxKind, String)> {
  language
    .parse(text)
    .syntax()
    .descendants_with_tokens()
    .filter_map(NodeOrToken::into_token)
    .map(|token| {
      let (kind, text) = significant(&token);
      (kind, text.to_owned())
    })
    .filter(|(kind, text)| !language.trivia(*kind) || !text.is_empty())
    .collect()
}

#[test]
#[ignore = "formats and reconstructs sampled texts"]
fn roundtrip() {
  let seed = env::var("ROUNDTRIP_SEED")
    .map_or_else(|_| fastrand::u64(..), |seed| seed.parse::<u64>().unwrap());

  let count = env::var("ROUNDTRIP_SAMPLES")
    .map_or(100, |count| count.parse::<usize>().unwrap());

  eprintln!("seed {seed}, {count} samples per grammar");

  let checks: [fn(&Language, &str) -> Option<Violation>; 2] =
    [formatting, construction];

  let violations = thread::scope(|scope| {
    EXAMPLES
      .iter()
      .map(|example| {
        scope.spawn(move || {
          let language = example.language();

          let mut rng = fastrand::Rng::with_seed(seed);

          let samples = Sampler::new(language, seed, 8)
            .samples(count)
            .into_iter()
            .chain(example.samples())
            .collect::<Vec<String>>();

          let mutants = samples
            .iter()
            .filter(|sample| !sample.is_empty())
            .flat_map(|sample| {
              [
                differential::mutate(&mut rng, sample),
                respace(language, &mut rng, sample),
              ]
            })
            .collect::<Vec<String>>();

          let mut violations = Vec::new();

          for text in samples.iter().chain(&mutants) {
            for check in checks {
              let Some(violation) = check(language, text) else {
                continue;
              };

              let reduced = Reducer::new(language)
                .reduce(text, |text| check(language, text) == Some(violation));

              violations
                .push(format!("{} {violation:?}: {reduced:?}", example.name));
            }
          }

          violations.sort();
          violations.dedup();
          violations
        })
      })
      .collect::<Vec<thread::ScopedJoinHandle<Vec<String>>>>()
      .into_iter()
      .flat_map(|handle| handle.join().unwrap())
      .collect::<Vec<String>>()
  });

  assert_eq!(violations, Vec::<String>::new(), "seed {seed}");
}
