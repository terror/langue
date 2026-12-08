use super::*;

const BRACKETS: [(&str, &str); 3] = [("(", ")"), ("[", "]"), ("{", "}")];

pub(crate) struct LanguageConfiguration<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
  pub(crate) language: &'a Language,
}

impl LanguageConfiguration<'_, '_> {
  fn affixes(contents: &str, kind: ExtractKind) -> Vec<Literal> {
    let Ok(hir) = regex_syntax::parse(contents) else {
      return Vec::new();
    };

    Extractor::new()
      .kind(kind)
      .extract(&hir)
      .literals()
      .map_or_default(<[Literal]>::to_vec)
  }

  pub(crate) fn artifacts(compilation: &Compilation) -> Vec<Artifact> {
    vec![Artifact::json(
      "language-configuration.json",
      &LanguageConfiguration::new(compilation).json(),
    )]
  }

  pub(crate) fn brackets(&self) -> Vec<[String; 2]> {
    BRACKETS
      .into_iter()
      .filter(|(open, close)| self.literal(open) && self.literal(close))
      .map(|(open, close)| [open.into(), close.into()])
      .collect()
  }

  fn comment(contents: &str) -> Option<(&'static str, Value)> {
    let prefixes = Self::affixes(contents, ExtractKind::Prefix);

    let [prefix] = prefixes.as_slice() else {
      return None;
    };

    let open = str::from_utf8(prefix.as_bytes()).ok()?;

    if open.is_empty() {
      return None;
    }

    if !prefix.is_exact()
      && let [suffix] = Self::affixes(contents, ExtractKind::Suffix).as_slice()
      && let Ok(close) = str::from_utf8(suffix.as_bytes())
      && !close.is_empty()
      && !close.contains('\n')
    {
      return Some(("blockComment", json!([open, close])));
    }

    Some(("lineComment", json!(open)))
  }

  fn comments(&self) -> Map<String, Value> {
    let mut comments = Map::new();

    for token in self.tokens(StandardHighlight::Comment) {
      if let Some((key, value)) = Self::comment(token.regex.contents()) {
        comments.entry(key).or_insert(value);
      }
    }

    comments
  }

  fn json(&self) -> Value {
    let brackets = self.brackets();

    let pairs = brackets
      .iter()
      .cloned()
      .chain(self.quotes())
      .collect::<Vec<[String; 2]>>();

    json!({
      "autoClosingPairs": pairs,
      "brackets": brackets,
      "comments": self.comments(),
      "surroundingPairs": pairs,
    })
  }

  pub(crate) fn line_comment(&self) -> Option<String> {
    self
      .comments()
      .remove("lineComment")?
      .as_str()
      .map(str::to_owned)
  }

  fn literal(&self, literal: &str) -> bool {
    self.language.patterns.iter().any(|(_, pattern)| {
      matches!(pattern, Pattern::Literal(text) if text == literal)
    })
  }

  pub(crate) fn new<'a>(
    compilation: &'a Compilation,
  ) -> LanguageConfiguration<'a, 'a> {
    LanguageConfiguration {
      grammar: compilation.context.grammar(),
      language: compilation.language,
    }
  }

  pub(crate) fn quotes(&self) -> Vec<[String; 2]> {
    let mut quotes = Vec::new();

    for token in self.tokens(StandardHighlight::String) {
      let contents = token.regex.contents();

      let suffixes = Self::affixes(contents, ExtractKind::Suffix);

      for prefix in Self::affixes(contents, ExtractKind::Prefix) {
        let Ok(quote) = str::from_utf8(prefix.as_bytes()) else {
          continue;
        };

        let pair = [quote.to_owned(), quote.to_owned()];

        if quote.chars().count() == 1
          && suffixes
            .iter()
            .any(|suffix| suffix.as_bytes() == prefix.as_bytes())
          && !quotes.contains(&pair)
        {
          quotes.push(pair);
        }
      }
    }

    quotes
  }

  fn tokens(
    &self,
    highlight: StandardHighlight,
  ) -> impl Iterator<Item = &TokenDeclaration<'_>> {
    self.grammar.tokens.iter().filter(move |token| {
      self
        .language
        .kind(token.name.text)
        .and_then(|kind| self.language.highlights.name(kind))
        .and_then(|name| name.parse::<StandardHighlight>().ok())
        == Some(highlight)
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn comment() {
    #[track_caller]
    fn case(contents: &str, expected: Option<(&str, &str)>) {
      assert_eq!(
        LanguageConfiguration::comment(contents)
          .map(|(key, value)| (key, value.to_string())),
        expected.map(|(key, value)| (key, value.to_owned())),
      );
    }

    case(r"--[^\n]*", Some(("lineComment", r#""--""#)));
    case("#", Some(("lineComment", r##""#""##)));
    case(r"#[^\n]*\n", Some(("lineComment", r##""#""##)));
    case(
      r"/\*([^*]|\*[^/])*\*/",
      Some(("blockComment", r#"["/*","*/"]"#)),
    );
    case(r"(#|//)[^\n]*", None);
    case(r"[^\n]*", None);
  }

  #[test]
  fn language_configuration() {
    let artifacts = Backend::LanguageConfiguration
      .generate(
        indoc! {r#"
        grammar foo;
        token bar = /"[^"]*"|'[^']*'|``[^`]*``/ @highlight(string);
        trivia baz = /--[^\n]*/ @highlight(comment);
        trivia qux = /#[^\n]*/ @highlight(comment);
        Quux = '(' bar* ')' '[';
      "#},
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts,
      vec![Artifact {
        contents: indoc! {r#"
          {
            "autoClosingPairs": [
              [
                "(",
                ")"
              ],
              [
                "\"",
                "\""
              ],
              [
                "'",
                "'"
              ]
            ],
            "brackets": [
              [
                "(",
                ")"
              ]
            ],
            "comments": {
              "lineComment": "--"
            },
            "surroundingPairs": [
              [
                "(",
                ")"
              ],
              [
                "\"",
                "\""
              ],
              [
                "'",
                "'"
              ]
            ]
          }
        "#}
        .into(),
        path: "language-configuration.json".into(),
      }],
    );
  }
}
