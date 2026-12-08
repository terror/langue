use super::*;

pub(crate) struct LarkGrammar<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
  pub(crate) language: &'a Language,
}

impl<'src> LarkGrammar<'_, 'src> {
  pub(crate) fn artifacts(
    compilation: &Compilation,
  ) -> CompileResult<Vec<Artifact>> {
    let Compilation {
      context, language, ..
    } = compilation;

    let grammar = context.grammar();

    Backend::Lark.check_modes(grammar)?;

    Backend::Lark.check_layouts(grammar)?;

    Backend::Lark.check_annotation(
      grammar,
      AnnotationKind::Immediate,
      "immediate tokens",
    )?;

    Backend::Lark.check_tokens(&grammar.tokens, |token| {
      TokenRegex::first_match_shorter(token.regex.contents())
        .then_some(TokenRegex::FIRST_MATCH_SHORTER)
    })?;

    Ok(vec![Artifact::new(
      "grammar.lark",
      LarkGrammar { context, language },
    )])
  }

  fn bounded(&self, text: &str) -> Option<String> {
    Some(format!("{}{}", Self::escaped(text), self.lookahead(text)?))
  }

  fn continues(&self, text: &str, follower: char) -> bool {
    let extended = format!("{text}{follower}");
    self
      .language
      .lex(&extended)
      .first()
      .is_some_and(|lexeme| lexeme.range.end > text.len())
  }

  fn escape(character: char) -> String {
    match character {
      '\t' => "\\t".into(),
      '\n' => "\\n".into(),
      c if c.is_ascii_alphanumeric() => c.into(),
      c => format!("\\{c}"),
    }
  }

  fn escaped(text: &str) -> String {
    text.chars().map(Self::escape).collect()
  }

  fn expression(
    &self,
    expression: &Expression<'src>,
    end: bool,
  ) -> LarkExpression {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.expression(expression, end)
      }
      Expression::Choice(expressions) => LarkExpression::choice(
        &expressions
          .iter()
          .map(|expression| self.expression(expression, end))
          .collect::<Vec<LarkExpression>>(),
      ),
      Expression::Eof(_) if end => LarkExpression::Empty,
      Expression::Eof(_) => LarkExpression::Never,
      Expression::Literal(token) => {
        LarkExpression::Text(self.literal(&token.unescape()))
      }
      Expression::Name(token) => LarkExpression::Text(self.name(token.text)),
      Expression::Repetition {
        expression,
        operator,
      } => self.expression(expression, false).repeat(operator.text),
      Expression::Sequence(expressions) => LarkExpression::sequence(
        expressions
          .iter()
          .enumerate()
          .map(|(i, expression)| {
            self.expression(expression, end && i + 1 == expressions.len())
          })
          .collect(),
      ),
    }
  }

  fn literal(&self, text: &str) -> String {
    self
      .bounded(text)
      .map_or_else(|| quote(text, '"'), |pattern| format!("/{pattern}/"))
  }

  fn lookahead(&self, text: &str) -> Option<String> {
    let followers = (' '..='~')
      .chain(['\t', '\n'])
      .filter(|&follower| self.continues(text, follower))
      .collect::<Vec<char>>();

    let unicode = ['\u{a0}', 'ä', 'π', '—', '一']
      .into_iter()
      .any(|follower| self.continues(text, follower));

    if followers.is_empty() && !unicode {
      return None;
    }

    let mut class = String::new();

    let mut i = 0;

    while i < followers.len() {
      let start = followers[i];

      let mut end = start;

      while i + 1 < followers.len()
        && u32::from(followers[i + 1]) == u32::from(end) + 1
      {
        i += 1;
        end = followers[i];
      }

      class.push_str(&Self::escape(start));

      if end != start {
        class.push('-');
        class.push_str(&Self::escape(end));
      }

      i += 1;
    }

    if unicode {
      class.push_str("\\x80-\\U0010ffff");
    }

    Some(format!("(?![{class}])"))
  }

  fn name(&self, name: &str) -> String {
    if self.context.rule(name).is_some() {
      Self::rule(name)
    } else {
      Self::terminal(name)
    }
  }

  fn perl_class(class: bool, character: char) -> Option<String> {
    if !matches!(character, 's' | 'S' | 'w' | 'W') {
      return None;
    }

    let ranges = PortableRegex::ranges(character)
      .into_iter()
      .map(|(start, end)| {
        if start == end {
          Self::unicode(start)
        } else {
          format!("{}-{}", Self::unicode(start), Self::unicode(end))
        }
      })
      .collect::<String>();

    Some(if class { ranges } else { format!("[{ranges}]") })
  }

  fn regex(contents: &str) -> String {
    match contents.strip_prefix("(?i)") {
      Some(contents) => {
        format!(
          "(?i:{})",
          PortableRegex::translate(contents, Self::perl_class)
        )
      }
      None => PortableRegex::translate(contents, Self::perl_class),
    }
  }

  fn regex_keyword(&self, token: &TokenDeclaration) -> Option<String> {
    let kind = self.language.kind(token.name.text)?;

    let (keyword, _) = self
      .language
      .patterns
      .iter()
      .find(|(other, _)| *other == kind)?
      .1
      .regex_keyword()?;

    Some(format!(
      "{}{}",
      Self::regex(token.regex.contents()),
      self.lookahead(keyword).unwrap_or_default(),
    ))
  }

  fn rule(name: &str) -> String {
    format!("r_{}", name.to_ascii_lowercase())
  }

  fn terminal(name: &str) -> String {
    format!("T_{}", name.to_ascii_uppercase())
  }

  fn unicode(character: char) -> String {
    let code = u32::from(character);

    match code {
      _ if character.is_ascii_alphanumeric() => character.into(),
      0..0x100 => format!("\\x{code:02x}"),
      0x100..0x10000 => format!("\\u{code:04x}"),
      _ => format!("\\U{code:08x}"),
    }
  }
}

impl Display for LarkGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    if let Some(entry) = grammar.entry() {
      writeln!(f, "start: {}", Self::rule(entry.name.text))?;
    }

    for rule in &grammar.rules {
      let end = grammar
        .entry()
        .is_some_and(|entry| entry.name.text == rule.name.text);

      let alternatives = rule
        .alternatives
        .iter()
        .filter_map(|alternative| {
          match self.expression(&alternative.expression, end) {
            LarkExpression::Empty => Some(String::new()),
            LarkExpression::Never => None,
            LarkExpression::Text(text) => Some(text),
          }
        })
        .collect::<Vec<String>>();

      writeln!(
        f,
        "{}: {}",
        Self::rule(rule.name.text),
        alternatives.join(" | ")
      )?;
    }

    let token = |kind: SyntaxKind| {
      grammar
        .tokens
        .iter()
        .find(|token| self.language.kind(token.name.text) == Some(kind))
    };

    let reserved = grammar
      .tokens
      .iter()
      .flat_map(|token| self.language.regex_keywords(token))
      .collect::<HashSet<SyntaxKind>>();

    for declaration in &grammar.tokens {
      let keywords = self
        .language
        .keywords(declaration)
        .into_iter()
        .map(|keyword| {
          self
            .bounded(keyword)
            .unwrap_or_else(|| Self::escaped(keyword))
        })
        .chain(
          self
            .language
            .regex_keywords(declaration)
            .into_iter()
            .filter_map(token)
            .filter_map(|keyword| self.regex_keyword(keyword)),
        )
        .collect::<Vec<String>>();

      let regex = self
        .language
        .kind(declaration.name.text)
        .filter(|kind| reserved.contains(kind))
        .and_then(|_| self.regex_keyword(declaration))
        .unwrap_or_else(|| Self::regex(declaration.regex.contents()));

      if keywords.is_empty() {
        writeln!(f, "{}: /{regex}/", Self::terminal(declaration.name.text))?;
      } else {
        writeln!(
          f,
          "{}: /(?!{})(?:{regex})/",
          Self::terminal(declaration.name.text),
          keywords.join("|"),
        )?;
      }
    }

    for token in grammar.tokens.iter().filter(|token| token.trivia) {
      writeln!(f, "%ignore {}", Self::terminal(token.name.text))?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn bounded() {
    let grammar =
      Parser::parse(r"grammar foo; token foo = /\w+/; Bar = 'bar' foo;")
        .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      LarkGrammar {
        context: &context,
        language: &Language::new(&context).unwrap(),
      }
      .bounded("bar")
      .unwrap(),
      r"bar(?![0-9A-Z\_a-z\x80-\U0010ffff])",
    );
  }

  #[test]
  fn display() {
    let grammar = Parser::parse(
      r#"
        grammar foo;
        token name = /[a-z-]+/;
        trivia space = /\s+/;
        Items = Item eof;
        Item = | Pair: name '=' name | Quoted: '"' | Keyword: 'bar' | Empty: eof;
      "#,
    )
    .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      LarkGrammar {
        context: &context,
        language: &Language::new(&context).unwrap(),
      }
      .to_string(),
      indoc! {r#"
        start: r_items
        r_items: r_item
        r_item: T_NAME "=" T_NAME | "\"" | /bar(?![\-a-z])/
        T_NAME: /(?!bar(?![\-a-z]))(?:[a-z-]+)/
        T_SPACE: /[\x09-\x0d\x20\x85\xa0\u1680\u2000-\u200a\u2028-\u2029\u202f\u205f\u3000]+/
        %ignore T_SPACE
      "#},
    );
  }

  #[test]
  fn insensitive() {
    let grammar =
      Parser::parse("grammar foo; token bar = /(?i)[a-z]+/; Baz = bar 'qux';")
        .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      LarkGrammar {
        context: &context,
        language: &Language::new(&context).unwrap(),
      }
      .to_string(),
      indoc! {"
        start: r_baz
        r_baz: T_BAR /qux(?![A-Za-z])/
        T_BAR: /(?!qux(?![A-Za-z]))(?:(?i:[a-z]+))/
      "},
    );
  }

  #[test]
  fn keywords() {
    let grammar =
      Parser::parse("grammar foo; token foo = /[=!]+/; Bar = foo '=';")
        .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      Language::new(&context)
        .unwrap()
        .keywords(&grammar.tokens[0]),
      vec!["="],
    );
  }

  #[test]
  fn regex() {
    #[track_caller]
    fn case(contents: &str, expected: &str) {
      assert_eq!(LarkGrammar::regex(contents), expected);
    }

    case(
      r"\s",
      r"[\x09-\x0d\x20\x85\xa0\u1680\u2000-\u200a\u2028-\u2029\u202f\u205f\u3000]",
    );
    case(
      r"(?i)[^\s=]",
      r"(?i:[^\x09-\x0d\x20\x85\xa0\u1680\u2000-\u200a\u2028-\u2029\u202f\u205f\u3000=])",
    );
    case(r"\\s\d", r"\\s\d");
  }
}
