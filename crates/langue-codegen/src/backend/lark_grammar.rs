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

    Backend::Lark.check_tokens(&grammar.tokens, |token| {
      TokenRegex::first_match_shorter(token.regex.contents())
        .then_some(TokenRegex::FIRST_MATCH_SHORTER)
    })?;

    Ok(vec![Artifact::new(
      "grammar.lark",
      LarkGrammar { context, language },
    )])
  }

  pub(crate) fn behind(language: &Language, token: Token) -> Option<String> {
    let tables = language.tables()?;

    let table = tables.first()?;

    let next = |state: usize, byte: u8| {
      table.transitions[state][usize::from(table.classes[usize::from(byte)])]
    };

    let firsts = if token.kind == TokenKind::Ident {
      (0..=u8::MAX)
        .filter(|byte| next(1, *byte) != 0)
        .collect::<Vec<u8>>()
    } else {
      token.unescape().bytes().take(1).collect::<Vec<u8>>()
    };

    let kinds = table
      .ends
      .iter()
      .enumerate()
      .filter_map(|(state, end)| {
        let kind = (*end)?;

        firsts
          .iter()
          .any(|first| table.ends[next(state, *first)].is_none())
          .then_some(kind)
      })
      .collect::<BTreeSet<SyntaxKind>>();

    let mut trivia = hir::ClassUnicode::empty();

    let mut other = hir::ClassUnicode::empty();

    for (kind, pattern) in &language.patterns {
      if !kinds.contains(kind) {
        continue;
      }

      let lasts = Self::lasts(pattern)?;

      if language.trivia(*kind) {
        trivia.union(&lasts);
      } else {
        other.union(&lasts);
      }
    }

    let mut overlap = trivia.clone();

    overlap.intersect(&other);

    if !overlap.ranges().is_empty() {
      return None;
    }

    if trivia.ranges().is_empty() {
      return Some(String::new());
    }

    let class = trivia
      .ranges()
      .iter()
      .map(|range| {
        if range.start() == range.end() {
          Self::unicode(range.start())
        } else {
          format!(
            "{}-{}",
            Self::unicode(range.start()),
            Self::unicode(range.end())
          )
        }
      })
      .collect::<String>();

    Some(format!("(?<![{class}])"))
  }

  fn bounded(&self, text: &str) -> Option<String> {
    Some(format!("{}{}", Self::escaped(text), self.lookahead(text)?))
  }

  fn class(characters: &[char], render: fn(char) -> String) -> String {
    let mut class = String::new();

    let mut i = 0;

    while i < characters.len() {
      let start = characters[i];

      let mut end = start;

      while i + 1 < characters.len()
        && u32::from(characters[i + 1]) == u32::from(end) + 1
      {
        i += 1;
        end = characters[i];
      }

      class.push_str(&render(start));

      if end != start {
        class.push('-');
        class.push_str(&render(end));
      }

      i += 1;
    }

    class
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

  fn exact(&self, table: &DfaTable, kind: SyntaxKind) -> Option<String> {
    if !Self::uniform(table) {
      return None;
    }

    let same = |end: SyntaxKind| {
      end == kind || self.language.contextual(end) == Some(kind)
    };

    let mut groups = BTreeMap::<LarkPattern, Vec<usize>>::new();

    let mut foreign = Vec::new();

    for state in
      (2..table.ends.len()).filter(|state| table.ends[*state].is_some_and(same))
    {
      groups
        .entry(Self::longer(table, state, |_| true)?)
        .or_default()
        .push(state);

      foreign.push(Self::longer(table, state, |end| !same(end))?);
    }

    if foreign.iter().all(Self::short) {
      return None;
    }

    let mut alternatives = Vec::new();

    for (longer, states) in groups {
      let body = LarkPattern::paths(
        table,
        &[(1, LarkPattern::Empty)],
        |state| states.contains(&state),
        |_| false,
      )?;

      if longer == LarkPattern::NEVER {
        alternatives.push(body.to_string());
      } else {
        alternatives.push(format!("{body}(?!{longer})"));
      }
    }

    if alternatives.len() == 1 {
      return alternatives.pop();
    }

    Some(format!("(?:{})", alternatives.join("|")))
  }

  fn exclusive(
    &self,
    tables: &[DfaTable],
    token: &TokenDeclaration,
    regex: String,
  ) -> String {
    let (Some(table), Some(kind)) =
      (tables.first(), self.language.kind(token.name.text))
    else {
      return regex;
    };

    let groups = table.exclusions(kind);

    if groups.is_empty() {
      return regex;
    }

    let characters = |bytes: &[u8]| {
      bytes.iter().copied().map(char::from).collect::<Vec<char>>()
    };

    let firsts = groups
      .iter()
      .flat_map(|(firsts, _)| characters(firsts))
      .collect::<BTreeSet<char>>()
      .into_iter()
      .collect::<Vec<char>>();

    let alternatives = groups
      .iter()
      .map(|(firsts, followers)| {
        format!(
          "(?=[{}])(?>{regex})(?![{}])",
          Self::class(&characters(firsts), Self::unicode),
          Self::class(&characters(followers), Self::unicode),
        )
      })
      .chain([format!(
        "(?![{}])(?:{regex})",
        Self::class(&firsts, Self::unicode)
      )])
      .collect::<Vec<String>>();

    format!("(?:{})", alternatives.join("|"))
  }

  fn expression(
    &self,
    expression: &Expression<'src>,
    end: bool,
  ) -> LarkExpression {
    match expression {
      Expression::Annotated {
        expression: inner, ..
      } => match expression
        .immediate()
        .and_then(|token| self.immediate(token))
      {
        Some(immediate) => LarkExpression::Text(immediate),
        None => self.expression(inner, end),
      },
      Expression::Field { expression, .. } => self.expression(expression, end),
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

  fn immediate(&self, token: Token) -> Option<String> {
    let behind = Self::behind(self.language, token)?;

    if behind.is_empty() {
      return None;
    }

    if token.kind == TokenKind::Ident {
      return Some(Self::immediate_terminal(token.text));
    }

    let text = token.unescape();

    Some(format!(
      "/{behind}{}{}/",
      Self::escaped(&text),
      self.lookahead(&text).unwrap_or_default(),
    ))
  }

  fn immediate_terminal(name: &str) -> String {
    format!("{}__IMMEDIATE", Self::terminal(name))
  }

  fn last(hir: &hir::Hir) -> hir::ClassUnicode {
    match hir.kind() {
      hir::HirKind::Alternation(alternatives) => {
        let mut class = hir::ClassUnicode::empty();

        for alternative in alternatives {
          class.union(&Self::last(alternative));
        }

        class
      }
      hir::HirKind::Capture(capture) => Self::last(&capture.sub),
      hir::HirKind::Class(hir::Class::Bytes(_)) => {
        hir::ClassUnicode::new([hir::ClassUnicodeRange::new('\0', char::MAX)])
      }
      hir::HirKind::Class(hir::Class::Unicode(class)) => class.clone(),
      hir::HirKind::Concat(elements) => {
        let mut class = hir::ClassUnicode::empty();

        for element in elements.iter().rev() {
          class.union(&Self::last(element));

          if !element.nullable() {
            break;
          }
        }

        class
      }
      hir::HirKind::Empty | hir::HirKind::Look(_) => hir::ClassUnicode::empty(),
      hir::HirKind::Literal(literal) => str::from_utf8(&literal.0)
        .ok()
        .and_then(|text| text.chars().last())
        .map_or_else(hir::ClassUnicode::empty, |character| {
          hir::ClassUnicode::new([hir::ClassUnicodeRange::new(
            character, character,
          )])
        }),
      hir::HirKind::Repetition(repetition) => Self::last(&repetition.sub),
    }
  }

  fn lasts(pattern: &Pattern) -> Option<hir::ClassUnicode> {
    match pattern {
      Pattern::Literal(text) => {
        let character = text.chars().last()?;
        Some(hir::ClassUnicode::new([hir::ClassUnicodeRange::new(
          character, character,
        )]))
      }
      Pattern::Regex(regex) => {
        Some(Self::last(&regex_syntax::parse(regex.as_str()).ok()?))
      }
    }
  }

  fn literal(&self, text: &str) -> String {
    if let Some(pattern) = self.longest(text) {
      return format!("/{pattern}/");
    }

    self
      .bounded(text)
      .map_or_else(|| quote(text, '"'), |pattern| format!("/{pattern}/"))
  }

  fn longer(
    table: &DfaTable,
    state: usize,
    accept: impl Fn(SyntaxKind) -> bool,
  ) -> Option<LarkPattern> {
    let mut starts = Vec::new();

    for byte in 0..=u8::MAX {
      let next =
        table.transitions[state][usize::from(table.classes[usize::from(byte)])];

      if next == 0 {
        continue;
      }

      starts.push((next, LarkPattern::Class(BTreeSet::from([byte]))));
    }

    LarkPattern::paths(
      table,
      &starts,
      |state| table.ends[state].is_some_and(&accept),
      |state| table.ends[state].is_some(),
    )
  }

  fn longest(&self, text: &str) -> Option<String> {
    let kind = self.language.patterns.iter().find_map(|(kind, pattern)| {
      matches!(pattern, Pattern::Literal(literal) if literal == text)
        .then_some(*kind)
    })?;

    let tables = self.language.tables()?;

    let table = tables.first().filter(|table| Self::uniform(table))?;

    let state = text.bytes().fold(1, |state, byte| {
      table.transitions[state][usize::from(table.classes[usize::from(byte)])]
    });

    if table.ends[state] != Some(kind) {
      return None;
    }

    let escaped = Self::escaped(text);

    let longer = Self::longer(table, state, |_| true)?;

    if Self::short(&longer) {
      return None;
    }

    Some(format!("{escaped}(?!{longer})"))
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

    let mut class = Self::class(&followers, Self::escape);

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

  fn perl_class(in_class: bool, character: char) -> Option<String> {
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

    Some(if in_class {
      ranges
    } else {
      format!("[{ranges}]")
    })
  }

  fn preempted(
    &self,
    tables: &[DfaTable],
    token: &TokenDeclaration,
  ) -> Option<String> {
    let table = tables.first()?;

    let kind = self.language.kind(token.name.text)?;

    let position = |kind: SyntaxKind| {
      self
        .language
        .patterns
        .iter()
        .position(|(other, _)| *other == kind)
    };

    let overlaps = table.overlaps();

    let extensions = table.extensions();

    let earlier = self
      .context
      .grammar()
      .tokens
      .iter()
      .filter(|other| {
        let Some(other) = self.language.kind(other.name.text) else {
          return false;
        };

        position(other) < position(kind)
          && (overlaps.contains(&(other, kind))
            || extensions.contains(&(kind, other)))
      })
      .map(|other| format!("(?>{})", Self::regex(other.regex.contents())))
      .collect::<Vec<String>>();

    if earlier.is_empty() {
      return None;
    }

    let continuations = table.continuations(kind);

    let ascii = continuations
      .iter()
      .filter(|byte| byte.is_ascii())
      .map(|&byte| char::from(byte))
      .collect::<Vec<char>>();

    let mut class = Self::class(&ascii, Self::unicode);

    if continuations.iter().any(|byte| !byte.is_ascii()) {
      class.push_str("\\x80-\\U0010ffff");
    }

    let boundary = if class.is_empty() {
      String::new()
    } else {
      format!("(?![{class}])")
    };

    Some(format!("(?!(?:{}){boundary})", earlier.join("|")))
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

  fn short(longer: &LarkPattern) -> bool {
    *longer == LarkPattern::NEVER || matches!(longer, LarkPattern::Class(_))
  }

  fn terminal(name: &str) -> String {
    format!("T_{}", name.to_ascii_uppercase())
  }

  fn unicode(character: char) -> String {
    let code = u32::from(character);

    match code {
      _ if character.is_ascii_alphanumeric() => character.into(),
      _ if character.is_ascii_punctuation() => format!("\\{character}"),
      0..0x100 => format!("\\x{code:02x}"),
      0x100..0x10000 => format!("\\u{code:04x}"),
      _ => format!("\\U{code:08x}"),
    }
  }

  fn uniform(table: &DfaTable) -> bool {
    table
      .transitions
      .iter()
      .enumerate()
      .skip(1)
      .all(|(state, row)| {
        row
          .iter()
          .all(|next| *next == 0 || table.accepts[*next] == table.ends[state])
      })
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

    let tables = self.language.tables().unwrap_or_default();

    for declaration in &grammar.tokens {
      let exact = tables
        .first()
        .zip(self.language.kind(declaration.name.text))
        .and_then(|(table, kind)| self.exact(table, kind));

      if let Some(exact) = exact {
        writeln!(f, "{}: /{exact}/", Self::terminal(declaration.name.text))?;
        continue;
      }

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

      let regex = format!(
        "{}{}",
        self.preempted(&tables, declaration).unwrap_or_default(),
        self.exclusive(&tables, declaration, regex),
      );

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

    let mut immediates = BTreeMap::new();

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          let Some(token) = expression
            .immediate()
            .filter(|token| token.kind == TokenKind::Ident)
          else {
            return;
          };

          if let Some(behind) = Self::behind(self.language, token)
            .filter(|behind| !behind.is_empty())
          {
            immediates.insert(token.text, behind);
          }
        });
      }
    }

    for (name, behind) in immediates {
      writeln!(
        f,
        "{}: /{behind}/ {}",
        Self::immediate_terminal(name),
        Self::terminal(name),
      )?;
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
  fn class() {
    let artifacts = Backend::Lark
      .generate(
        r"grammar foo; trivia bar = /[\\\]^]/; Baz = 'qux' 'quux' @immediate;",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {r#"
        start: r_baz
        r_baz: "qux" /(?<![\\-\^])quux/
        T_BAR: /[\\\]^]/
        %ignore T_BAR
      "#},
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
  fn exact() {
    #[track_caller]
    fn case(grammar: &str, expected: &str) {
      assert_eq!(
        Backend::Lark.generate(grammar, None).unwrap()[0].contents,
        expected,
      );
    }

    case(
      "grammar foo; token bar = /[0-9]+/; token baz = /[0-9]+\\.[0-9]+/; Qux = bar '.' | baz;",
      indoc! {r#"
        start: r_qux
        r_qux: T_BAR "." | T_BAZ
        T_BAR: /[0-9]+(?!(?:[0-9]|\.[0-9]))/
        T_BAZ: /[0-9]+\.[0-9]+/
      "#},
    );

    case(
      "grammar foo; token bar = /a\\.b/; Baz = 'a' '.' | bar;",
      indoc! {r#"
        start: r_baz
        r_baz: /a(?!\.b)/ "." | T_BAR
        T_BAR: /a\.b/
      "#},
    );
  }

  #[test]
  fn exclusive() {
    let grammar =
      Parser::parse("grammar foo; token bar = /-?[0-9]+/; token baz = /[0-9a-z]+/; Qux = bar baz;").unwrap();

    let context = Context::new(&grammar);

    let language = Language::new(&context).unwrap();

    let lark = LarkGrammar {
      context: &context,
      language: &language,
    };

    assert_eq!(
      lark.exclusive(
        &language.tables().unwrap(),
        &grammar.tokens[0],
        "bar".into(),
      ),
      "(?:(?=[0-9])(?>bar)(?![a-z])|(?![0-9])(?:bar))",
    );
  }

  #[test]
  fn immediate() {
    let artifacts = Backend::Lark
      .generate(
        "grammar foo; token bar = /[a-z]+/; trivia baz = / +/; Qux = bar '(' @immediate bar @immediate;",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {r"
        start: r_qux
        r_qux: T_BAR /(?<![\x20])\(/ T_BAR__IMMEDIATE
        T_BAR: /[a-z]+/
        T_BAZ: / +/
        T_BAR__IMMEDIATE: /(?<![\x20])/ T_BAR
        %ignore T_BAZ
      "},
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
  fn preempted() {
    let grammar =
      Parser::parse("grammar foo; token bar = /[0-9]+/; token baz = /[0-9a-z]+/; Qux = bar baz;").unwrap();

    let context = Context::new(&grammar);

    let language = Language::new(&context).unwrap();

    let lark = LarkGrammar {
      context: &context,
      language: &language,
    };

    assert_eq!(
      lark
        .preempted(&language.tables().unwrap(), &grammar.tokens[1])
        .unwrap(),
      "(?!(?:(?>[0-9]+))(?![0-9a-z]))",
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
