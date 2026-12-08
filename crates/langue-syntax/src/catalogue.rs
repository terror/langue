use super::*;

const DEPTH: usize = 6;

#[derive(Debug, PartialEq)]
pub struct Catalogue {
  pub states: Vec<State>,
}

impl Catalogue {
  fn canonical(
    language: &Language,
    probes: &HashMap<SyntaxKind, String>,
    text: &str,
    reached: impl Fn(&str) -> bool,
  ) -> String {
    let separator = Self::separator(language);

    let join = |tokens: &[(SyntaxKind, String)]| {
      tokens
        .iter()
        .map(|(_, token)| token.as_str())
        .collect::<Vec<&str>>()
        .join(separator)
    };

    let mut tokens = language
      .lex(text)
      .into_iter()
      .filter(|lexeme| !language.trivia(lexeme.kind))
      .map(|lexeme| (lexeme.kind, text[lexeme.range].to_owned()))
      .collect::<Vec<(SyntaxKind, String)>>();

    if !reached(&join(&tokens)) {
      return text.to_owned();
    }

    for index in 0..tokens.len() {
      let Some(probe) = probes.get(&tokens[index].0) else {
        continue;
      };

      let previous = mem::replace(&mut tokens[index].1, probe.clone());

      if !reached(&join(&tokens)) {
        tokens[index].1 = previous;
      }
    }

    join(&tokens)
  }

  fn examples(
    language: &Language,
    samples: &[String],
    probes: &HashMap<SyntaxKind, String>,
  ) -> BTreeMap<usize, String> {
    let separator = Self::separator(language);

    let probes = probes.values().collect::<BTreeSet<&String>>();

    let mut examples = BTreeMap::<usize, String>::new();

    let mut consider = |input: String| {
      let Some(site) = language.parse(&input).site else {
        return;
      };

      let shorter = examples
        .get(&site)
        .is_none_or(|example| (input.len(), &input) < (example.len(), example));

      if shorter {
        examples.insert(site, input);
      }
    };

    for sample in samples {
      let cuts = language
        .lex(sample)
        .into_iter()
        .filter(|lexeme| !language.trivia(lexeme.kind))
        .map(|lexeme| lexeme.range.start)
        .chain(iter::once(sample.len()));

      for cut in cuts {
        let prefix = &sample[..cut];

        consider(prefix.to_owned());

        for probe in &probes {
          consider(format!("{prefix}{separator}{probe}"));
        }
      }
    }

    examples
  }

  #[must_use]
  pub fn new(language: &Language, seed: u64, count: usize) -> Self {
    let samples = Sampler::new(language, seed, DEPTH).samples(count);

    let probes = Self::probes(language, &samples);

    let examples = Self::examples(language, &samples, &probes);

    let reducer = Reducer::new(language);

    let states = language
      .sites
      .iter()
      .enumerate()
      .map(|(site, rule)| {
        let example = examples.get(&site).map(|example| {
          let reached =
            |candidate: &str| language.parse(candidate).site == Some(site);

          let example = reducer.reduce(example, reached);

          Self::canonical(language, &probes, &example, reached)
        });

        let message = example.as_ref().and_then(|example| {
          language
            .parse(example)
            .errors
            .first()
            .map(|error| error.message.clone())
        });

        State {
          custom: language.messages.contains_key(&site),
          example,
          message,
          rule: rule.clone(),
        }
      })
      .collect();

    Self { states }
  }

  fn probes(
    language: &Language,
    samples: &[String],
  ) -> HashMap<SyntaxKind, String> {
    let mut probes = HashMap::new();

    for text in language
      .literals()
      .chain(samples.iter().map(String::as_str))
    {
      for lexeme in language.lex(text) {
        if language.trivia(lexeme.kind) {
          continue;
        }

        let token = &text[lexeme.range];

        let shorter = probes.get(&lexeme.kind).is_none_or(|probe: &String| {
          (token.len(), token) < (probe.len(), probe)
        });

        if shorter {
          probes.insert(lexeme.kind, token.to_owned());
        }
      }
    }

    probes
  }

  fn separator(language: &Language) -> &'static str {
    let spaced = language
      .lex(" ")
      .iter()
      .all(|lexeme| language.trivia(lexeme.kind));

    if spaced { " " } else { "" }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn catalogue() {
    let language = "
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = / +/;
      Baz = Qux*;
      Qux = 'let' bar '=' bar ';';
    "
    .parse::<Language>()
    .unwrap();

    assert_eq!(
      Catalogue::new(&language, 0, 10)
        .states
        .into_iter()
        .filter_map(|state| Some((state.example?, state.message?)))
        .collect::<Vec<(String, String)>>(),
      [
        (";", "expected one of `'let'`, end of file, found `;`"),
        ("let", "expected `bar`, found end of file"),
        ("let a", "expected `'='`, found end of file"),
        ("let a =", "expected `bar`, found end of file"),
        ("let a = a", "expected `';'`, found end of file"),
      ]
      .map(|(example, message)| (example.to_owned(), message.to_owned()))
      .to_vec(),
    );
  }
}
