use super::*;

const ATTEMPTS: usize = 16;

const LOOKAHEAD: usize = 3;

pub(crate) struct Repairer<'a> {
  cut: usize,
  index: usize,
  kinds: Vec<SyntaxKind>,
  language: &'a Language,
  probes: Vec<(SyntaxKind, String)>,
  text: &'a str,
  tokens: Vec<Lexeme>,
  truncated: bool,
}

impl<'a> Repairer<'a> {
  fn deletion(&self, index: usize) -> Edit {
    let found = &self.tokens[index].range;

    let gap = &self.text[self.previous(index)..found.start];

    if index > 0 && !gap.contains('\n') {
      return Edit {
        range: self.previous(index)..found.end,
        text: String::new(),
      };
    }

    let spaces = self.text[found.end..]
      .chars()
      .take_while(|character| *character == ' ' || *character == '\t')
      .count();

    Edit {
      range: found.start..found.end + spaces,
      text: String::new(),
    }
  }

  fn describe(&self, kind: SyntaxKind, text: &str) -> String {
    if self.language.named(kind) {
      format!("`{}` `{text}`", self.language.name(kind))
    } else {
      format!("`{text}`")
    }
  }

  fn insertions(&self, index: usize, probe: &str) -> Vec<Edit> {
    let edit = |position: usize, text: String| Edit {
      range: position..position,
      text,
    };

    let previous = self.previous(index);

    let glued = edit(previous, probe.into());

    let spaced = edit(previous, format!(" {probe}"));

    let Some(found) = self.tokens.get(index) else {
      return vec![glued, spaced];
    };

    if index == 0 {
      return vec![
        edit(found.range.start, format!("{probe} ")),
        edit(found.range.start, probe.into()),
      ];
    }

    let gap = &self.text[previous..found.range.start];

    if gap.is_empty() || gap.contains('\n') {
      vec![glued, spaced]
    } else {
      vec![spaced, glued]
    }
  }

  pub(crate) fn new(
    language: &'a Language,
    text: &'a str,
    offset: usize,
  ) -> Self {
    let tokens = language
      .lex(text)
      .into_iter()
      .filter(|lexeme| !language.trivia(lexeme.kind))
      .collect::<Vec<Lexeme>>();

    let index = tokens
      .iter()
      .position(|token| token.range.start >= offset)
      .unwrap_or(tokens.len());

    let kinds = tokens
      .iter()
      .take(index + LOOKAHEAD + 1)
      .map(|token| token.kind)
      .collect();

    let last = tokens.get(index + LOOKAHEAD);

    let cut = last.map_or(text.len(), |token| token.range.end);

    let truncated = last.is_some();

    Self {
      cut,
      index,
      kinds,
      language,
      probes: Self::probes(language),
      text,
      tokens,
      truncated,
    }
  }

  fn previous(&self, index: usize) -> usize {
    index
      .checked_sub(1)
      .map_or(0, |previous| self.tokens[previous].range.end)
  }

  fn probes(language: &Language) -> Vec<(SyntaxKind, String)> {
    let mut sampler = Sampler::new(language, 0, 0);

    let mut probes = Vec::<(SyntaxKind, String)>::new();

    for (kind, pattern) in &language.patterns {
      if language.trivia(*kind) || probes.iter().any(|(other, _)| other == kind)
      {
        continue;
      }

      let probe = match pattern {
        Pattern::Literal(text) => Some(text.clone()),
        Pattern::Regex(_) => (0..ATTEMPTS)
          .filter_map(|_| sampler.lexeme(*kind))
          .filter(|text| language.lexes_as(text, *kind))
          .min_by_key(|text| (text.len(), text.clone())),
      };

      if let Some(probe) = probe.filter(|probe| language.lexes_as(probe, *kind))
      {
        probes.push((*kind, probe));
      }
    }

    probes
  }

  fn repair(
    &self,
    edits: Vec<Edit>,
    kinds: &[SyntaxKind],
    title: String,
  ) -> Option<Fix> {
    let edit = edits.into_iter().find(|edit| self.valid(edit, kinds))?;

    Some(Fix {
      edits: vec![edit],
      title,
    })
  }

  pub(crate) fn repairs(&self) -> Vec<Fix> {
    let index = self.index;

    let splice = |remove: usize, insert: Option<SyntaxKind>| {
      let mut kinds = self.kinds.clone();
      kinds.splice(index..index + remove, insert);
      kinds
    };

    let insertions = self.probes.iter().filter_map(|(kind, probe)| {
      self.repair(
        self.insertions(index, probe),
        &splice(0, Some(*kind)),
        format!("Insert {}", self.describe(*kind, probe)),
      )
    });

    let Some(found) = self.tokens.get(index) else {
      return insertions.collect();
    };

    let described = self.describe(found.kind, &self.text[found.range.clone()]);

    let deletion = self.repair(
      vec![self.deletion(index)],
      &splice(1, None),
      format!("Delete {described}"),
    );

    let fixes = insertions.chain(deletion).collect::<Vec<Fix>>();

    if !fixes.is_empty() {
      return fixes;
    }

    self
      .probes
      .iter()
      .filter(|(kind, _)| *kind != found.kind)
      .filter_map(|(kind, probe)| {
        self.repair(
          vec![Edit {
            range: found.range.clone(),
            text: probe.clone(),
          }],
          &splice(1, Some(*kind)),
          format!("Replace {described} with {}", self.describe(*kind, probe)),
        )
      })
      .collect()
  }

  fn valid(&self, edit: &Edit, kinds: &[SyntaxKind]) -> bool {
    let mut candidate = self.text[..self.cut].to_owned();

    edit.apply(&mut candidate);

    let lexed = self
      .language
      .lex(&candidate)
      .into_iter()
      .filter(|lexeme| !self.language.trivia(lexeme.kind))
      .map(|lexeme| lexeme.kind)
      .collect::<Vec<SyntaxKind>>();

    if lexed != kinds {
      return false;
    }

    let limit = if self.truncated {
      candidate.len()
    } else {
      usize::MAX
    };

    self.language.parse(&candidate).errors.iter().all(|error| {
      error.range.start < edit.range.start || error.range.start >= limit
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn repairs() {
    #[track_caller]
    fn case(text: &str, expected: &[(&str, &str)]) {
      let language = "
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = /\\s+/;
        Baz = Qux*;
        Qux = 'let' bar '=' bar ';' | 'do' '(' Baz ')';
      "
      .parse::<Language>()
      .unwrap();

      let offset = language.parse(text).errors[0].range.start;

      assert_eq!(
        language
          .repairs(text, offset)
          .into_iter()
          .map(|fix| {
            let mut text = text.to_owned();

            for edit in &fix.edits {
              edit.apply(&mut text);
            }

            (fix.title, text)
          })
          .collect::<Vec<(String, String)>>(),
        expected
          .iter()
          .map(|(title, text)| ((*title).to_owned(), (*text).to_owned()))
          .collect::<Vec<(String, String)>>(),
      );
    }

    case("let a b;", &[("Insert `=`", "let a = b;")]);
    case("let a = b", &[("Insert `;`", "let a = b;")]);
    case("; let a = b;", &[("Delete `;`", "let a = b;")]);
    case("let a = = b;", &[("Delete `=`", "let a = b;")]);
    case("do (\nlet a = b;", &[("Insert `)`", "do (\nlet a = b;)")]);
    case("let a = ;", &[("Insert `bar` `b`", "let a = b ;")]);
    case(
      "let ( = a;",
      &[("Replace `(` with `bar` `b`", "let b = a;")],
    );
  }
}
