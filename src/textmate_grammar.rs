use super::*;

pub(crate) struct TextmateGrammar<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
  pub(crate) language: &'a Language,
  pub(crate) name: &'src str,
}

impl TextmateGrammar<'_, '_> {
  fn alternation(mut literals: Vec<&str>) -> String {
    literals.sort_by_key(|literal| Reverse(literal.len()));

    literals
      .into_iter()
      .map(regex::escape)
      .collect::<Vec<String>>()
      .join("|")
  }

  fn captures(&self, group: usize, kind: SyntaxKind) -> Map<String, Value> {
    self
      .highlight(kind)
      .map(|scope| (group.to_string(), json!({ "name": scope })))
      .into_iter()
      .collect()
  }

  fn emitted(&self, kind: SyntaxKind) -> bool {
    self.highlight(kind).is_some() || self.language.modes.action(kind).is_some()
  }

  fn end(&self, mode: usize) -> (String, Map<String, Value>) {
    let mut alternatives = Vec::new();

    let mut captures = Map::new();

    let mut group = 1;

    for token in &self.grammar.tokens {
      let kind = self.kind(token);

      if self.language.modes.action(kind) != Some(Action::Pop)
        || !self.language.modes.active(kind, mode)
      {
        continue;
      }

      let Some(regex) = Self::regex(token) else {
        continue;
      };

      alternatives.push(format!("({regex})"));

      captures.extend(self.captures(group, kind));

      group += self.groups(kind) + 1;
    }

    if alternatives.is_empty() {
      return ("(?!)".into(), captures);
    }

    (alternatives.join("|"), captures)
  }

  fn groups(&self, kind: SyntaxKind) -> usize {
    self
      .language
      .patterns
      .iter()
      .find_map(|(other, pattern)| match pattern {
        Pattern::Regex(regex) if *other == kind => {
          Some(regex.captures_len() - 1)
        }
        Pattern::Literal(_) | Pattern::Regex(_) => None,
      })
      .unwrap_or_default()
  }

  fn highlight(&self, kind: SyntaxKind) -> Option<String> {
    Some(self.scope(self.language.highlights.name(kind)?))
  }

  fn include(&self, mode: usize) -> String {
    match mode.checked_sub(1) {
      Some(index) => format!("#{}", self.grammar.modes[index].text),
      None => "$self".into(),
    }
  }

  fn kind(&self, token: &TokenDeclaration) -> SyntaxKind {
    self
      .language
      .kind(token.name.text)
      .unwrap_or(SyntaxKind::ERROR_TOKEN)
  }

  fn literals(&self) -> Vec<Value> {
    let (keywords, operators) = self
      .language
      .patterns
      .iter()
      .filter_map(|(_, pattern)| match pattern {
        Pattern::Literal(text) => Some(text.as_str()),
        Pattern::Regex(_) => None,
      })
      .partition::<Vec<&str>, _>(|text| Pattern::word(text));

    let mut patterns = Vec::new();

    if !keywords.is_empty() {
      patterns.push(json!({
        "match": format!(r"\b(?:{})\b", Self::alternation(keywords)),
        "name": self.scope("keyword"),
      }));
    }

    if !operators.is_empty() {
      patterns.push(json!({
        "match": Self::alternation(operators),
        "name": self.scope("operator"),
      }));
    }

    patterns
  }

  fn mode(&self, mode: usize) -> Vec<Value> {
    let mut patterns = Vec::new();

    for token in &self.grammar.tokens {
      let kind = self.kind(token);

      if !self.language.modes.active(kind, mode) {
        continue;
      }

      let Some(regex) = Self::regex(token) else {
        continue;
      };

      if let Some(Action::Push(target)) = self.language.modes.action(kind) {
        let (end, end_captures) = self.end(target);

        patterns.push(json!({
          "begin": regex,
          "beginCaptures": self.captures(0, kind),
          "end": end,
          "endCaptures": end_captures,
          "patterns": [{ "include": self.include(target) }],
        }));

        continue;
      }

      if let Some(scope) = self.highlight(kind) {
        patterns.push(json!({ "match": regex, "name": scope }));
      }
    }

    if mode == 0 {
      patterns.extend(self.literals());
    }

    patterns
  }

  fn regex(token: &TokenDeclaration) -> Option<String> {
    let regex = PortableRegex::new(token.regex.contents())?;

    if regex.insensitive {
      Some(format!("(?i:{})", regex.contents))
    } else {
      Some(regex.contents.into())
    }
  }

  fn scope(&self, highlight: &str) -> String {
    format!("{}.{}", Self::standard_scope(highlight), self.name)
  }

  fn standard_scope(highlight: &str) -> &str {
    match highlight {
      "decorator" => "entity.name.function.decorator",
      "function" => "entity.name.function",
      "keyword" => "keyword.other",
      "namespace" => "entity.name.namespace",
      "number" => "constant.numeric",
      "operator" => "keyword.operator",
      "parameter" => "variable.parameter",
      "property" => "variable.other.property",
      "regexp" => "string.regexp",
      "type" => "entity.name.type",
      "variable" => "variable.other",
      _ => highlight,
    }
  }
}

impl Emit for TextmateGrammar<'_, '_> {
  fn emit(
    context: &Context<'_, '_>,
    language: &Language,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    let grammar = context.grammar();

    let textmate = TextmateGrammar {
      grammar,
      language,
      name: grammar.name.map_or("", |name| name.text),
    };

    let diagnostics = grammar
      .tokens
      .iter()
      .filter(|token| textmate.emitted(textmate.kind(token)))
      .filter_map(|token| {
        let message = if Self::regex(token).is_none() {
          "cannot export inline regex flags or `(?P<name>...)` groups to TextMate"
        } else if TokenRegex::first_match_shorter(token.regex.contents()) {
          "cannot export regexes whose first match is shorter than their longest match to TextMate"
        } else {
          return None;
        };

        Some(Diagnostic::new(message, token.regex.range()))
      })
      .collect::<Vec<Diagnostic>>();

    if !diagnostics.is_empty() {
      return Err(diagnostics);
    }

    Ok(vec![Artifact::new(
      &format!("{}.tmLanguage.json", textmate.name),
      textmate,
    )])
  }
}

impl Display for TextmateGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let repository = self
      .grammar
      .modes
      .iter()
      .enumerate()
      .map(|(index, mode)| {
        (
          mode.text.to_owned(),
          json!({ "patterns": self.mode(index + 1) }),
        )
      })
      .collect::<Map<String, Value>>();

    let grammar = json!({
      "name": self.name,
      "patterns": self.mode(0),
      "repository": repository,
      "scopeName": format!("source.{}", self.name),
    });

    writeln!(f, "{grammar:#}")
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn modes() {
    let artifacts = Backend::Textmate
      .generate(indoc! {r#"
        grammar foo;
        mode bar;
        token baz = /"/ @push(bar);
        token qux = /(')/ @mode(bar) @pop @highlight(string);
        token quux = /(?i)x/ @mode(bar) @pop @highlight(number);
        token corge = /\{/ @mode(bar) @push(default);
        token grault = /\}/ @pop;
        token garply = /(?s)y/;
        Waldo = baz;
      "#})
      .unwrap();

    assert_eq!(
      serde_json::from_str::<Value>(&artifacts[0].contents).unwrap(),
      json!({
        "name": "foo",
        "patterns": [
          {
            "begin": "\"",
            "beginCaptures": {},
            "end": "(('))|((?i:x))",
            "endCaptures": {
              "1": { "name": "string.foo" },
              "3": { "name": "constant.numeric.foo" },
            },
            "patterns": [{ "include": "#bar" }],
          },
        ],
        "repository": {
          "bar": {
            "patterns": [
              { "match": "(')", "name": "string.foo" },
              { "match": "(?i:x)", "name": "constant.numeric.foo" },
              {
                "begin": "\\{",
                "beginCaptures": {},
                "end": "(\\})",
                "endCaptures": {},
                "patterns": [{ "include": "$self" }],
              },
            ],
          },
        },
        "scopeName": "source.foo",
      }),
    );
  }

  #[test]
  fn standard_scope() {
    #[track_caller]
    fn case(highlight: &str, expected: &str) {
      assert_eq!(TextmateGrammar::standard_scope(highlight), expected);
    }

    case("comment", "comment");
    case("decorator", "entity.name.function.decorator");
    case("function", "entity.name.function");
    case("keyword", "keyword.other");
    case("namespace", "entity.name.namespace");
    case("number", "constant.numeric");
    case("operator", "keyword.operator");
    case("parameter", "variable.parameter");
    case("property", "variable.other.property");
    case("regexp", "string.regexp");
    case("string", "string");
    case("type", "entity.name.type");
    case("variable", "variable.other");
  }
}
