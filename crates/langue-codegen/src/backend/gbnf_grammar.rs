use super::*;

pub(crate) struct GbnfGrammar {
  rules: Vec<(String, String)>,
}

impl GbnfGrammar {
  pub(crate) fn alternatives(expressions: Vec<LarkExpression>) -> String {
    expressions
      .into_iter()
      .filter_map(|expression| match expression {
        LarkExpression::Empty => Some("\"\"".into()),
        LarkExpression::Never => None,
        LarkExpression::Text(text) => Some(text),
      })
      .collect::<Vec<String>>()
      .join(" | ")
  }

  pub(crate) fn artifacts(
    compilation: &Compilation,
  ) -> CompileResult<Vec<Artifact>> {
    let grammar = compilation.context.grammar();

    Backend::Gbnf.check_modes(grammar)?;

    Backend::Gbnf.check_layouts(grammar)?;

    let pattern = |token: &TokenDeclaration| {
      Self::pattern(token, &Self::keywords(compilation, token))
    };

    Backend::Gbnf
      .check_tokens(&grammar.tokens, |token| pattern(token).err())?;

    let mut compiler = GbnfCompiler::new(compilation);

    let mut rules = compiler.rules();

    rules.extend(grammar.tokens.iter().filter_map(|token| {
      Some((Self::name("t", token.name.text), pattern(token).ok()?))
    }));

    rules.extend(compiler.restricted);

    let trivia = compiler.trivia.join(" | ");

    if !trivia.is_empty() {
      rules.push(("ws".into(), format!("({trivia})*")));
    }

    if compiler.separated {
      rules.push(("sep".into(), format!("({trivia})+")));
    }

    Ok(vec![Artifact::new("grammar.gbnf", GbnfGrammar { rules })])
  }

  fn character(character: char) -> String {
    match character {
      '\t' => "\\t".into(),
      '\n' => "\\n".into(),
      '\r' => "\\r".into(),
      '-' | '[' | '\\' | ']' | '^' => Self::hex(character),
      ' ' => character.into(),
      character if character.is_ascii_graphic() => character.into(),
      character => Self::hex(character),
    }
  }

  fn characters(class: &hir::ClassUnicode) -> Option<Vec<String>> {
    let mut characters = Vec::new();

    for range in class.ranges() {
      for character in range.start()..=range.end() {
        if characters.len() == 1024 {
          return None;
        }

        characters.push(character.to_string());
      }
    }

    Some(characters)
  }

  pub(crate) fn class(class: &hir::ClassUnicode) -> String {
    let mut negated = class.clone();

    negated.negate();

    let (negation, ranges) = if negated.ranges().len() < class.ranges().len() {
      ("^", negated.ranges())
    } else {
      ("", class.ranges())
    };

    let items = ranges
      .iter()
      .map(|range| {
        if range.start() == range.end() {
          Self::character(range.start())
        } else {
          format!(
            "{}-{}",
            Self::character(range.start()),
            Self::character(range.end())
          )
        }
      })
      .collect::<String>();

    format!("[{negation}{items}]")
  }

  fn hex(character: char) -> String {
    let code = u32::from(character);

    if code <= 0xff {
      format!("\\x{code:02X}")
    } else if code <= 0xffff {
      format!("\\u{code:04X}")
    } else {
      format!("\\U{code:08X}")
    }
  }

  pub(crate) fn keywords(
    compilation: &Compilation,
    token: &TokenDeclaration,
  ) -> Vec<String> {
    let mut keywords = compilation
      .language
      .keywords(token)
      .into_iter()
      .map(str::to_string)
      .collect::<Vec<String>>();

    let Some(dfa) = GbnfDfa::new(&[token.regex.contents().to_string()]) else {
      return keywords;
    };

    let earlier = compilation
      .context
      .grammar()
      .tokens
      .iter()
      .take_while(|other| other.name.text != token.name.text);

    for other in earlier {
      let Some(strings) = regex_syntax::parse(other.regex.contents())
        .ok()
        .and_then(|hir| Self::strings(&hir))
      else {
        continue;
      };

      keywords.extend(strings.into_iter().filter(|text| dfa.matches(text)));
    }

    keywords
  }

  pub(crate) fn name(prefix: &str, name: &str) -> String {
    format!("{prefix}-{}", name.replace('_', "-"))
  }

  fn pattern(
    token: &TokenDeclaration,
    keywords: &[String],
  ) -> Result<String, &'static str> {
    let hir = regex_syntax::parse(token.regex.contents())
      .map_err(|_| "invalid regexes")?;

    let pattern = Self::regex(&hir)?;

    if keywords.is_empty() {
      return Ok(pattern);
    }

    let keywords = keywords.iter().map(String::as_str).collect::<Vec<&str>>();

    Self::subtract(&hir, &keywords)?.ok_or("tokens that only match keywords")
  }

  fn regex(hir: &hir::Hir) -> Result<String, &'static str> {
    match hir.kind() {
      hir::HirKind::Alternation(alternatives) => Ok(format!(
        "({})",
        alternatives
          .iter()
          .map(Self::regex)
          .collect::<Result<Vec<String>, &str>>()?
          .join(" | ")
      )),
      hir::HirKind::Capture(capture) => Self::regex(&capture.sub),
      hir::HirKind::Class(hir::Class::Bytes(class)) => class
        .to_unicode_class()
        .map(|class| Self::class(&class))
        .ok_or("non-Unicode regexes"),
      hir::HirKind::Class(hir::Class::Unicode(class)) => Ok(Self::class(class)),
      hir::HirKind::Concat(elements) => Ok(
        elements
          .iter()
          .map(Self::regex)
          .collect::<Result<Vec<String>, &str>>()?
          .join(" "),
      ),
      hir::HirKind::Empty => Ok("\"\"".into()),
      hir::HirKind::Literal(hir::Literal(bytes)) => str::from_utf8(bytes)
        .map(|text| quote(text, '"'))
        .map_err(|_| "non-Unicode regexes"),
      hir::HirKind::Look(_) => Err("anchors or word boundaries"),
      hir::HirKind::Repetition(repetition) => Self::repetition(repetition),
    }
  }

  pub(crate) fn rename(body: &str, names: &HashMap<String, String>) -> String {
    let mut renamed = String::new();

    let mut characters = body.chars().peekable();

    while let Some(character) = characters.next() {
      if character == '"' || character == '[' {
        let close = if character == '"' { '"' } else { ']' };

        renamed.push(character);

        while let Some(character) = characters.next() {
          renamed.push(character);

          if character == '\\' {
            renamed.extend(characters.next());
          } else if character == close {
            break;
          }
        }

        continue;
      }

      if !(character.is_ascii_alphanumeric() || character == '-') {
        renamed.push(character);
        continue;
      }

      let mut word = character.to_string();

      while let Some(&character) = characters.peek() {
        if !(character.is_ascii_alphanumeric() || character == '-') {
          break;
        }

        word.push(character);

        characters.next();
      }

      renamed.push_str(names.get(&word).unwrap_or(&word));
    }

    renamed
  }

  fn repetition(repetition: &hir::Repetition) -> Result<String, &'static str> {
    if !repetition.greedy {
      return Err("lazy repetitions");
    }

    let mut sub = &repetition.sub;

    while let hir::HirKind::Capture(capture) = sub.kind() {
      sub = &capture.sub;
    }

    let operand = if matches!(sub.kind(), hir::HirKind::Concat(_)) {
      format!("({})", Self::regex(sub)?)
    } else {
      Self::regex(sub)?
    };

    let operator = match (repetition.min, repetition.max) {
      (0, None) => "*".into(),
      (1, None) => "+".into(),
      (0, Some(1)) => "?".into(),
      (min, None) => format!("{{{min},}}"),
      (min, Some(max)) if min == max => format!("{{{min}}}"),
      (min, Some(max)) => format!("{{{min},{max}}}"),
    };

    Ok(format!("{operand}{operator}"))
  }

  fn step(head: &hir::Hir, tail: &hir::Hir) -> Result<String, &'static str> {
    let head = Self::regex(head)?;

    if matches!(tail.kind(), hir::HirKind::Empty) {
      Ok(head)
    } else {
      Ok(format!("{head} {}", Self::regex(tail)?))
    }
  }

  pub(crate) fn strings(hir: &hir::Hir) -> Option<Vec<String>> {
    const LIMIT: usize = 1024;

    let strings = match hir.kind() {
      hir::HirKind::Alternation(alternatives) => {
        let mut strings = Vec::new();

        for alternative in alternatives {
          strings.extend(Self::strings(alternative)?);
        }

        strings
      }
      hir::HirKind::Capture(capture) => Self::strings(&capture.sub)?,
      hir::HirKind::Class(hir::Class::Bytes(class)) => {
        Self::characters(&class.to_unicode_class()?)?
      }
      hir::HirKind::Class(hir::Class::Unicode(class)) => {
        Self::characters(class)?
      }
      hir::HirKind::Concat(elements) => {
        let mut strings = vec![String::new()];

        for element in elements {
          let suffixes = Self::strings(element)?;

          if strings.len() * suffixes.len() > LIMIT {
            return None;
          }

          strings = strings
            .iter()
            .flat_map(|prefix| {
              suffixes
                .iter()
                .map(move |suffix| format!("{prefix}{suffix}"))
            })
            .collect();
        }

        strings
      }
      hir::HirKind::Empty => vec![String::new()],
      hir::HirKind::Literal(hir::Literal(bytes)) => {
        vec![str::from_utf8(bytes).ok()?.to_string()]
      }
      hir::HirKind::Look(_) => return None,
      hir::HirKind::Repetition(repetition) => {
        let max = repetition.max?;

        let mut strings = Vec::new();

        for count in repetition.min..=max {
          let elements = (0..count)
            .map(|_| (*repetition.sub).clone())
            .collect::<Vec<hir::Hir>>();

          strings.extend(Self::strings(&hir::Hir::concat(elements))?);
        }

        strings
      }
    };

    (strings.len() <= LIMIT).then_some(strings)
  }

  pub(crate) fn subtract(
    hir: &hir::Hir,
    keywords: &[&str],
  ) -> Result<Option<String>, &'static str> {
    if keywords.is_empty() {
      return Self::regex(hir).map(Some);
    }

    let mut alternatives = Vec::new();

    if hir.nullable() && !keywords.contains(&"") {
      alternatives.push("\"\"".to_string());
    }

    let firsts = keywords
      .iter()
      .filter_map(|keyword| keyword.chars().next())
      .collect::<BTreeSet<char>>();

    let mut groups = Vec::<(Vec<char>, hir::Hir, Vec<&str>)>::new();

    for &first in &firsts {
      let derivative = hir.derivative(first);

      if derivative.fails() {
        continue;
      }

      let rest = keywords
        .iter()
        .filter_map(|keyword| keyword.strip_prefix(first))
        .collect::<BTreeSet<&str>>()
        .into_iter()
        .collect::<Vec<&str>>();

      let group = groups
        .iter_mut()
        .find(|(_, other, keywords)| *other == derivative && *keywords == rest);

      match group {
        Some((characters, _, _)) => characters.push(first),
        None => groups.push((vec![first], derivative, rest)),
      }
    }

    for (characters, derivative, rest) in groups {
      let Some(tail) = Self::subtract(&derivative, &rest)? else {
        continue;
      };

      let head =
        if let [character] = characters.as_slice() {
          quote(&character.to_string(), '"')
        } else {
          Self::class(&hir::ClassUnicode::new(characters.into_iter().map(
            |character| hir::ClassUnicodeRange::new(character, character),
          )))
        };

      alternatives.push(format!("{head} {tail}"));
    }

    let firsts = hir::ClassUnicode::new(
      firsts
        .into_iter()
        .map(|first| hir::ClassUnicodeRange::new(first, first)),
    );

    for mut block in hir.blocks() {
      block.difference(&firsts);

      let Some(range) = block.ranges().first() else {
        continue;
      };

      let derivative = hir.derivative(range.start());

      alternatives.push(Self::step(
        &hir::Hir::class(hir::Class::Unicode(block)),
        &derivative,
      )?);
    }

    if alternatives.is_empty() {
      Ok(None)
    } else {
      Ok(Some(format!("({})", alternatives.join(" | "))))
    }
  }
}

impl Display for GbnfGrammar {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (name, body) in &self.rules {
      writeln!(f, "{name} ::= {body}")?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn display() {
    assert_eq!(
      Backend::Gbnf.generate(
        r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia baz = /[ \n]+/;
        Qux = Quux eof;
        Quux =
          | Corge: Quux '+' Quux @prec(1, left)
          | Grault: '-' Quux @prec(2, prefix)
          | Garply: Quux '!' @prec(3, postfix)
          | Waldo: bar;
      ",
        None,
      ),
      Ok(vec![Artifact::new(
        "grammar.gbnf",
        indoc! {r#"
          root ::= ws r-Qux
          r-Qux ::= r-Quux
          r-Quux ::= o-Quux ("+" ws o-Quux)*
          o-Quux ::= (("-" ws)+ t-bar ws ("!" ws)* | t-bar ws ("!" ws)*)
          t-bar ::= [a-z]+
          t-baz ::= [\n ]+
          ws ::= (t-baz)*
        "#},
      )]),
    );
  }

  #[test]
  fn boundaries() {
    assert_eq!(
      Backend::Gbnf.generate(
        r"
        grammar foo;
        token bar = /(?i)bar/;
        token baz = /[a-z]+/;
        trivia qux = /[ \n]+/;
        trivia quux = /#[^\n]*/;
        Corge = 'if' baz bar;
      ",
        None,
      ),
      Ok(vec![Artifact::new(
        "grammar.gbnf",
        indoc! {r##"
          root ::= ws r-Corge (t-quux)?
          r-Corge ::= "if" sep t-baz (sep t-bar ws | t20-bar ws)
          t-bar ::= [Bb] [Aa] [Rr]
          t-baz ::= ("b" ("" | "a" ("" | "r" ([a-z] [a-z]*) | [a-qs-z] [a-z]*) | [b-z] [a-z]*) | "i" ("" | "f" ([a-z] [a-z]*) | [a-eg-z] [a-z]*) | [ac-hj-z] [a-z]*)
          t-qux ::= [\n ]+
          t-quux ::= "#" [^\n]*
          f-quux ::= "\n" [\n ]*
          t20-bar ::= "B" [Aa] [Rr]
          ws ::= (t-qux | t-quux f-quux)*
          sep ::= (t-qux | t-quux f-quux)+
        "##},
      )]),
    );
  }

  #[test]
  fn immediate() {
    assert_eq!(
      Backend::Gbnf.generate(
        "grammar foo; trivia bar = / +/; Baz = 'qux' 'quux' @immediate;",
        None,
      ),
      Ok(vec![Artifact::new(
        "grammar.gbnf",
        indoc! {r#"
          root ::= ws r-Baz
          r-Baz ::= "qux" "quux" ws
          t-bar ::= " "+
          ws ::= (t-bar)*
        "#},
      )]),
    );
  }

  #[test]
  fn indirect() {
    assert_eq!(
      Backend::Gbnf.generate(
        r"grammar foo; token bar = /[0-9]+/; token baz = /[0-9]+\.[0-9]+/; token qux = /[a-z]+/; trivia quux = / +/; Corge = (bar | qux) '.' (bar | qux);",
        None,
      ),
      Ok(vec![Artifact::new(
        "grammar.gbnf",
        indoc! {r#"
          root ::= ws r-Corge
          r-Corge ::= (t-qux ws "." ws (t-bar ws | t-qux ws) | t-bar (sep "." ws (t-bar ws | t-qux ws) | "." (sep (t-bar ws | t-qux ws) | t-qux ws)))
          t-bar ::= [0-9]+
          t-baz ::= [0-9]+ "." [0-9]+
          t-qux ::= [a-z]+
          t-quux ::= " "+
          ws ::= (t-quux)*
          sep ::= (t-quux)+
        "#},
      )]),
    );
  }

  #[test]
  fn keywords() {
    #[track_caller]
    fn case(pattern: &str, keywords: &[&str], expected: Option<&str>) {
      assert_eq!(
        GbnfGrammar::subtract(&regex_syntax::parse(pattern).unwrap(), keywords),
        Ok(expected.map(str::to_string)),
      );
    }

    case(
      "[a-z]+",
      &["if"],
      Some(
        r#"("i" ("" | "f" ([a-z] [a-z]*) | [a-eg-z] [a-z]*) | [a-hj-z] [a-z]*)"#,
      ),
    );
    case(
      "[a-z]*",
      &["a", "ab"],
      Some(r#"("" | "a" ("b" ([a-z] [a-z]*) | [ac-z] [a-z]*) | [b-z] [a-z]*)"#),
    );
    case("a|bc", &["a"], Some(r#"("b" "c")"#));
    case("a", &["a"], None);
  }

  #[test]
  fn regex() {
    #[track_caller]
    fn case(pattern: &str, expected: Result<&str, &str>) {
      assert_eq!(
        GbnfGrammar::regex(&regex_syntax::parse(pattern).unwrap()),
        expected.map(str::to_string),
      );
    }

    case("", Ok(r#""""#));
    case("a|bc", Ok(r#"("a" | "bc")"#));
    case("(ab)*", Ok(r#""ab"*"#));
    case("(a[0-9])+", Ok(r#"("a" [0-9])+"#));
    case("a?b{2}c{2,}d{2,3}", Ok(r#""a"? "b"{2} "c"{2,} "d"{2,3}"#));
    case(".", Ok(r"[^\n]"));
    case(r"[-\]^\\]", Ok(r"[\x2D\x5C-\x5E]"));
    case("(?i)a", Ok("[Aa]"));
    case("(?-u:[a-z])", Ok("[a-z]"));
    case(
      r"[\x00\u{100}\u{1F600}é]",
      Ok(r"[\x00\xE9\u0100\U0001F600]"),
    );
    case("^a", Err("anchors or word boundaries"));
    case("a*?", Err("lazy repetitions"));
  }

  #[test]
  fn rename() {
    assert_eq!(
      GbnfGrammar::rename(
        r#"foo "foo\"" [foo\]] (foo-bar | foo)*"#,
        &HashMap::from([("foo".into(), "baz".into())]),
      ),
      r#"baz "foo\"" [foo\]] (foo-bar | baz)*"#,
    );
  }
}
