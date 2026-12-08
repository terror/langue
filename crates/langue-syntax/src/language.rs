use super::*;

#[derive(Debug)]
pub struct Language {
  pub(crate) contextual: KindMap<SyntaxKind>,
  pub(crate) embedded: BTreeMap<String, Language>,
  pub(crate) entry: Option<usize>,
  pub highlights: Highlights,
  pub(crate) immediates: Immediates,
  pub imports: bool,
  pub indent: usize,
  pub(crate) injections: Injections,
  pub kinds: Vec<Kind>,
  pub(crate) layouts: BTreeMap<Layout, SyntaxKind>,
  pub(crate) messages: HashMap<usize, String>,
  pub modes: Modes,
  pub(crate) names: Vec<String>,
  pub patterns: Vec<(SyntaxKind, Pattern)>,
  pub(crate) points: Vec<Point>,
  pub(crate) productions: Vec<Production>,
  pub(crate) samples: OnceLock<Vec<String>>,
  pub(crate) scanner: Scanner,
  pub(crate) scopes: KindMap<()>,
  pub(crate) sites: Vec<String>,
  pub(crate) trivia: KindMap<()>,
}

impl Language {
  pub(crate) fn accepts(
    &self,
    found: SyntaxKind,
    expected: SyntaxKind,
  ) -> bool {
    found == expected || self.contextual(found) == Some(expected)
  }

  fn block_production(&self, kind: SyntaxKind) -> Option<usize> {
    let mut productions = self
      .productions
      .iter()
      .enumerate()
      .filter(|(_, production)| production.kind == Some(kind));

    let (index, production) = productions.next()?;

    if productions.next().is_some()
      || !production.operators.is_empty()
      || !production.prefix.is_empty()
      || production
        .branches
        .iter()
        .any(|(branch, _)| *branch != Some(kind))
      || self
        .productions
        .iter()
        .enumerate()
        .any(|(other, production)| {
          other != index
            && (production
              .branches
              .iter()
              .any(|(branch, _)| *branch == Some(kind))
              || production
                .operators
                .iter()
                .chain(&production.prefix)
                .any(|operator| operator.kind == kind))
        })
    {
      return None;
    }

    Some(index)
  }

  fn bracketed(
    &self,
    text: &str,
    splices: &[Range<usize>],
    rule: usize,
    brackets: &[(String, String)],
  ) -> Option<String> {
    let mut text = text.to_owned();
    for range in splices.iter().rev() {
      if Search::node(self, &self.parse_rule(&text, rule), range.clone()) {
        continue;
      }
      text = brackets.iter().find_map(|(open, close)| {
        let wrapped = format!(
          "{}{open}{}{close}{}",
          &text[..range.start],
          &text[range.clone()],
          &text[range.end..],
        );
        Search::node(
          self,
          &self.parse_rule(&wrapped, rule),
          range.start..range.end + open.len() + close.len(),
        )
        .then_some(wrapped)
      })?;
    }
    self
      .parse_rule(&text, rule)
      .errors
      .is_empty()
      .then_some(text)
  }
  pub(crate) fn children(&self, node: &SyntaxNode) -> Vec<SyntaxElement> {
    node
      .children_with_tokens()
      .filter(|child| !self.trivia(child.kind()))
      .collect()
  }

  #[must_use]
  pub fn contextual(&self, kind: SyntaxKind) -> Option<SyntaxKind> {
    self.contextual.get(kind)
  }

  pub fn embed(&mut self, name: impl Into<String>, language: Self) {
    self.embedded.insert(name.into(), language);
  }

  #[must_use]
  pub fn embedded(&self, name: &str) -> Option<&Self> {
    self.embedded.get(name)
  }

  pub(crate) fn holes(&self, text: &str) -> Vec<Lexeme> {
    let lexemes = self.lex(text);

    let mut holes = Vec::new();

    let mut index = 0;

    while let Some(lexeme) = lexemes.get(index) {
      let sigils = lexemes[index..]
        .iter()
        .take_while(|lexeme| {
          lexeme.kind == SyntaxKind::ERROR_TOKEN
            && text[lexeme.range.clone()].chars().all(|c| c == '$')
        })
        .count();

      let dollars = lexemes[index..index + sigils]
        .iter()
        .map(|lexeme| lexeme.range.len())
        .sum::<usize>();

      let kind = match dollars {
        1 => Some(SyntaxKind::HOLE),
        3 => Some(SyntaxKind::ELLIPSIS),
        _ => None,
      };

      if let Some(kind) = kind
        && let Some(name) = lexemes.get(index + sigils)
        && Pattern::word(&text[name.range.clone()])
      {
        holes.push(Lexeme {
          kind,
          range: lexeme.range.start..name.range.end,
        });
        index += sigils + 1;
      } else {
        holes.push(lexeme.clone());
        index += 1;
      }
    }

    holes
  }

  #[must_use]
  pub fn immediate(&self, kind: SyntaxKind) -> Option<SyntaxKind> {
    self.immediates.immediate(kind)
  }

  #[must_use]
  pub fn injection(&self, kind: SyntaxKind) -> Option<&str> {
    self.injections.token(kind)
  }

  #[must_use]
  pub fn injections(&self, parse: &Parse) -> Vec<Injection> {
    if self.injections.is_empty() {
      return Vec::new();
    }

    let mut injections = Vec::<Injection>::new();

    let mut modes = vec![0];

    let mut run = false;

    for token in parse
      .syntax()
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      let range = Range::<usize>::from(token.text_range());

      let action = self.modes.action(token.kind());

      let mode = modes.last().copied().unwrap_or_default();

      if let Some(language) = self.injections.token(token.kind()) {
        injections.push(Injection {
          language: language.into(),
          range,
        });

        run = false;
      } else if action.is_none()
        && let Some(language) = self.injections.mode(mode)
      {
        match injections.last_mut() {
          Some(injection) if run => injection.range.end = range.end,
          _ => injections.push(Injection {
            language: language.into(),
            range,
          }),
        }

        run = true;
      } else {
        run = false;
      }

      match action {
        Some(Action::Pop) if modes.len() > 1 => {
          modes.pop();
        }
        Some(Action::Push(mode)) => modes.push(mode),
        Some(Action::Pop) | None => {}
      }
    }

    injections
  }

  #[must_use]
  pub fn keyword(&self, kind: SyntaxKind) -> Option<&str> {
    self
      .patterns
      .iter()
      .find(|(k, _)| *k == kind)
      .and_then(|(_, pattern)| pattern.keyword())
  }

  #[must_use]
  pub fn keywords(&self, token: &TokenDeclaration) -> Vec<&str> {
    let Some((_, regex)) = self.word(token) else {
      return Vec::new();
    };

    self
      .patterns
      .iter()
      .filter_map(|(_, pattern)| match pattern {
        Pattern::Literal(text)
          if regex.match_length(text) == Some(text.len()) =>
        {
          Some(text.as_str())
        }
        _ => None,
      })
      .collect()
  }

  pub fn kind(&self, name: &str) -> Option<SyntaxKind> {
    self
      .names
      .iter()
      .position(|other| other == name)
      .and_then(|index| u16::try_from(index).ok())
      .map(SyntaxKind)
  }

  #[must_use]
  pub fn kind_list(&self, kinds: &[usize]) -> String {
    let Some((last, rest)) = kinds.split_last() else {
      return String::new();
    };

    let last = &self.kinds[*last].name;

    if rest.is_empty() {
      return last.clone();
    }

    format!("{} or {last}", self.kind_names(rest, ", "))
  }

  #[must_use]
  pub fn kind_names(&self, kinds: &[usize], separator: &str) -> String {
    kinds
      .iter()
      .map(|kind| self.kinds[*kind].name.as_str())
      .collect::<Vec<&str>>()
      .join(separator)
  }

  #[must_use]
  pub fn layout(&self, kind: SyntaxKind) -> Option<Layout> {
    self
      .layouts
      .iter()
      .find(|(_, other)| **other == kind)
      .map(|(layout, _)| *layout)
  }

  #[must_use]
  pub fn legend(&self) -> Vec<&str> {
    let mut legend = Vec::new();

    for name in self
      .highlights
      .legend()
      .iter()
      .map(String::as_str)
      .chain(self.embedded.values().flat_map(Self::legend))
    {
      if !legend.contains(&name) {
        legend.push(name);
      }
    }

    legend
  }

  #[must_use]
  pub fn lex(&self, text: &str) -> Vec<Lexeme> {
    self.lex_lookahead(text).0
  }

  fn lex_incremental(
    &self,
    parse: &Parse,
    edit: &Edit,
    text: &str,
  ) -> Option<(Vec<Lexeme>, Vec<usize>)> {
    if !self.layouts.is_empty() || parse.lookahead.len() != parse.lexemes.len()
    {
      return None;
    }

    let mut horizon = 0;

    let unaffected = parse
      .lookahead
      .iter()
      .take_while(|lookahead| {
        horizon = horizon.max(**lookahead);
        horizon <= edit.range.start
      })
      .count();

    if unaffected == 0 || unaffected == parse.lexemes.len() {
      return None;
    }

    let mut modes = vec![0];

    for lexeme in &parse.lexemes[..unaffected] {
      self.transition(&mut modes, lexeme.kind);
    }

    let changed = edit.range.start + edit.text.len();

    let shift = |offset: usize| offset - edit.range.end + changed;

    let mut lexemes = parse.lexemes[..unaffected].to_vec();

    let mut lookahead = parse.lookahead[..unaffected].to_vec();

    let mut old = unaffected;

    let mut old_modes = modes.clone();

    let mut position = parse.lexemes[unaffected].range.start;

    while position < text.len() {
      if position >= changed {
        let unshifted = position - changed + edit.range.end;

        while let Some(lexeme) = parse.lexemes.get(old)
          && lexeme.range.start < unshifted
        {
          self.transition(&mut old_modes, lexeme.kind);
          old += 1;
        }

        if let Some(lexeme) = parse.lexemes.get(old)
          && lexeme.range.start == unshifted
          && old_modes == modes
        {
          lexemes.extend(parse.lexemes[old..].iter().map(|lexeme| Lexeme {
            kind: lexeme.kind,
            range: shift(lexeme.range.start)..shift(lexeme.range.end),
          }));

          lookahead
            .extend(parse.lookahead[old..].iter().map(|end| shift(*end)));

          return Some((lexemes, lookahead));
        }
      }

      let (lexeme, end) = self.scan(text, position, &mut modes);

      position = lexeme.range.end;

      lexemes.push(lexeme);

      lookahead.push(end);
    }

    Some((lexemes, lookahead))
  }

  fn lex_lookahead(&self, text: &str) -> (Vec<Lexeme>, Vec<usize>) {
    let bom = text
      .strip_prefix('\u{feff}')
      .map_or(0, |rest| text.len() - rest.len());

    let mut lexemes = Vec::new();

    let mut lookahead = Vec::new();

    if bom > 0 {
      lexemes.push(Lexeme {
        kind: SyntaxKind::BOM,
        range: 0..bom,
      });

      lookahead.push(bom);
    }

    let mut modes = vec![0];

    let mut position = bom;

    while position < text.len() {
      let (lexeme, end) = self.scan(text, position, &mut modes);

      position = lexeme.range.end;

      lexemes.push(lexeme);

      lookahead.push(end);
    }

    if !self.layouts.is_empty() {
      return (Indenter::layout(self, text, &lexemes), Vec::new());
    }

    (lexemes, lookahead)
  }

  fn lex_mode(&self, text: &str, mode: usize) -> Vec<Lexeme> {
    let mut lexemes = Vec::new();

    let mut modes = vec![mode];

    let mut position = 0;

    while position < text.len() {
      let (lexeme, _) = self.scan(text, position, &mut modes);

      position = lexeme.range.end;

      lexemes.push(lexeme);
    }

    lexemes
  }

  pub fn lexes_as(&self, text: &str, kind: SyntaxKind) -> bool {
    let modes = self.modes.active.get(&kind).map_or(&[0][..], Vec::as_slice);

    modes.iter().any(|mode| {
      matches!(
        self.lex_mode(text, *mode).as_slice(),
        [lexeme] if self.accepts(lexeme.kind, kind)
      )
    })
  }

  #[must_use]
  pub fn literal(&self, kind: SyntaxKind) -> bool {
    self.patterns.iter().any(|(other, pattern)| {
      *other == kind && matches!(pattern, Pattern::Literal(_))
    })
  }

  pub fn literals(&self) -> impl Iterator<Item = &str> {
    self
      .patterns
      .iter()
      .filter_map(|(_, pattern)| match pattern {
        Pattern::Literal(text) => Some(text.as_str()),
        Pattern::Regex(_) => None,
      })
  }

  pub fn messages(&mut self, text: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let mut inputs = HashMap::<usize, String>::new();

    for entry in MessageEntry::parse(text) {
      let (Some(input), Some(message)) = (entry.input, entry.message) else {
        diagnostics.push(Diagnostic::new(
          "message entries need an input line starting with `>` and a message",
          entry.range,
        ));
        continue;
      };

      let Some(site) = self.parse(&input).site else {
        diagnostics.push(Diagnostic::new(
          format!("`{input}` does not reach an error"),
          entry.range,
        ));
        continue;
      };

      if let Some(other) = inputs.get(&site) {
        diagnostics.push(Diagnostic::new(
          format!("`{input}` reaches the same error as `{other}`"),
          entry.range,
        ));
        continue;
      }

      inputs.insert(site, input);

      self.messages.insert(site, message);
    }

    diagnostics
  }

  #[must_use]
  pub fn mode_injection(&self, mode: usize) -> Option<&str> {
    self.injections.mode(mode)
  }

  #[must_use]
  pub fn name(&self, kind: SyntaxKind) -> &str {
    match kind {
      SyntaxKind::BOM => "BOM",
      SyntaxKind::ELLIPSIS => "ELLIPSIS",
      SyntaxKind::HOLE => "HOLE",
      _ => &self.names[usize::from(kind.0)],
    }
  }

  pub(crate) fn named(&self, kind: SyntaxKind) -> bool {
    self.patterns.iter().any(|(other, pattern)| {
      *other == kind && matches!(pattern, Pattern::Regex(_))
    })
  }

  pub fn new(context: &Context) -> Result<Self, Vec<Diagnostic>> {
    let diagnostics = Analyzer::analyze(context);

    if diagnostics.iter().any(Diagnostic::is_error) {
      return Err(diagnostics);
    }

    Compiler::compile(context)
  }

  fn only_child(&self, node: &SyntaxNode) -> Option<SyntaxNode> {
    let mut children = node
      .children_with_tokens()
      .filter(|child| !self.trivia(child.kind()));

    match (children.next(), children.next()) {
      (Some(NodeOrToken::Node(child)), None) => Some(child),
      _ => None,
    }
  }

  #[must_use]
  pub fn parse(&self, text: &str) -> Parse {
    let (lexemes, lookahead) = self.lex_lookahead(text);

    Parse {
      lookahead,
      ..Interpreter::parse(self, text, lexemes, self.entry, ()).0
    }
  }

  #[must_use]
  pub fn parse_as<N: AstNode>(&self, text: &str) -> Option<N> {
    let lexemes = self.lex(text);

    self
      .entry
      .into_iter()
      .chain(0..self.productions.len())
      .find_map(|rule| {
        let parse =
          Interpreter::parse(self, text, lexemes.clone(), Some(rule), ()).0;

        if !parse.errors.is_empty() {
          return None;
        }

        iter::successors(Some(parse.syntax()), |node| self.only_child(node))
          .find_map(N::cast)
      })
  }

  pub(crate) fn parse_holes(&self, text: &str, rule: usize) -> Parse {
    Interpreter::parse(self, text, self.holes(text), Some(rule), ()).0
  }

  fn parse_rule(&self, text: &str, rule: usize) -> Parse {
    let lexemes = self.lex(text);

    let end = lexemes
      .iter()
      .rposition(|lexeme| !lexeme.range.is_empty())
      .map_or(0, |index| index + 1);

    let parse =
      Interpreter::parse(self, text, lexemes[..end].to_vec(), Some(rule), ()).0;

    if parse.errors.is_empty() || end == lexemes.len() {
      return parse;
    }

    Interpreter::parse(self, text, lexemes, Some(rule), ()).0
  }

  #[must_use]
  pub fn points(&self) -> &[Point] {
    &self.points
  }

  pub fn quote<T>(
    &self,
    template: &str,
    splices: &[(&str, String)],
    cast: impl Fn(SyntaxNode) -> Option<T>,
  ) -> Option<T> {
    let mut text = String::new();

    let mut ranges = Vec::new();

    let mut rest = template;

    while let Some(start) = rest.find('$') {
      let sigils = if rest[start..].starts_with("$$$") {
        3
      } else {
        1
      };

      let name = &rest[start + sigils..];

      let name = &name[..name
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(name.len())];

      let Some((_, splice)) = splices.iter().find(|(other, _)| *other == name)
      else {
        text.push_str(&rest[..=start]);
        rest = &rest[start + 1..];
        continue;
      };

      text.push_str(&rest[..start]);

      if sigils == 1 {
        ranges.push(text.len()..text.len() + splice.len());
      }

      text.push_str(splice);

      rest = &rest[start + sigils + name.len()..];
    }

    text.push_str(rest);

    let brackets = Search::brackets(self);

    self
      .entry
      .into_iter()
      .chain(0..self.productions.len())
      .find_map(|rule| {
        let text = self.bracketed(&text, &ranges, rule, &brackets)?;

        let mut node = self.parse_rule(&text, rule).syntax();

        loop {
          let mut children = node.children();

          let (Some(child), None) = (children.next(), children.next()) else {
            return None;
          };

          if child.to_string().trim() != text.trim() {
            return None;
          }

          if let Some(value) = cast(child.clone()) {
            return Some(value);
          }

          node = child;
        }
      })
  }

  #[must_use]
  pub fn regex_keywords(&self, token: &TokenDeclaration) -> Vec<SyntaxKind> {
    let Some((word, regex)) = self.word(token) else {
      return Vec::new();
    };

    let matches = |text: &str| regex.match_length(text) == Some(text.len());

    self
      .patterns
      .iter()
      .filter(|(kind, pattern)| {
        let Some((keyword, insensitive)) = pattern.regex_keyword() else {
          return false;
        };

        let cased = !insensitive
          || matches(&keyword.to_lowercase()) && matches(&keyword.to_uppercase());

        *kind != word
          && matches(keyword)
          && cased
          && matches!(self.lex(keyword).as_slice(), [lexeme] if lexeme.kind == *kind)
      })
      .map(|(kind, _)| *kind)
      .collect()
  }

  #[must_use]
  pub fn repair(
    &self,
    text: &str,
    parse: &Parse,
    diagnostics: &[Diagnostic],
  ) -> Vec<Diagnostic> {
    diagnostics
      .iter()
      .map(|diagnostic| {
        if !parse.errors.contains(diagnostic) {
          return diagnostic.clone();
        }

        Diagnostic {
          fixes: self.repairs(text, diagnostic.range.start),
          ..diagnostic.clone()
        }
      })
      .collect()
  }

  pub(crate) fn repairs(&self, text: &str, offset: usize) -> Vec<Fix> {
    Repairer::new(self, text, offset).repairs()
  }

  #[must_use]
  pub fn reparse(&self, parse: &Parse, edit: &Edit, text: &str) -> Parse {
    let (lexemes, lookahead) = self
      .lex_incremental(parse, edit, text)
      .unwrap_or_else(|| self.lex_lookahead(text));

    let reparsed = parse
      .relex(edit, &lexemes, text)
      .or_else(|| self.reparse_block(parse, edit, &lexemes, text))
      .unwrap_or_else(|| {
        Interpreter::parse(self, text, lexemes, self.entry, ()).0
      });

    Parse {
      lookahead,
      ..reparsed
    }
  }

  fn reparse_block(
    &self,
    parse: &Parse,
    edit: &Edit,
    lexemes: &[Lexeme],
    text: &str,
  ) -> Option<Parse> {
    if !self.layouts.is_empty() {
      return None;
    }

    let range = TextRange::new(
      TextSize::try_from(edit.range.start).ok()?,
      TextSize::try_from(edit.range.end).ok()?,
    );

    let node = match parse.syntax().covering_element(range) {
      NodeOrToken::Node(node) => node,
      NodeOrToken::Token(token) => token.parent()?,
    };

    node
      .ancestors()
      .find_map(|node| self.reparse_node(parse, &node, edit, lexemes, text))
  }

  fn reparse_node(
    &self,
    parse: &Parse,
    node: &SyntaxNode,
    edit: &Edit,
    lexemes: &[Lexeme],
    text: &str,
  ) -> Option<Parse> {
    let production = self.block_production(node.kind())?;

    let mut tokens = node
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| !self.trivia(token.kind()));

    let second = tokens.nth(1)?;

    let last = tokens.last()?;

    if edit.range.start < usize::from(second.text_range().end())
      || edit.range.end > usize::from(last.text_range().start())
      || !self.literal(last.kind())
    {
      return None;
    }

    let start = usize::from(node.text_range().start());

    let old_end = usize::from(node.text_range().end());

    let end = old_end + edit.text.len() - edit.range.len();

    let first = lexemes.partition_point(|lexeme| lexeme.range.start < start);

    let after = lexemes.partition_point(|lexeme| lexeme.range.start < end);

    let content = lexemes[first..after]
      .iter()
      .find(|lexeme| !self.trivia(lexeme.kind))?
      .range
      .start..old_end;

    let old_first = parse
      .lexemes
      .partition_point(|lexeme| lexeme.range.start < start);

    let old_after = parse
      .lexemes
      .partition_point(|lexeme| lexeme.range.start < old_end);

    let old_next = parse.lexemes[old_after..]
      .iter()
      .find(|lexeme| !self.trivia(lexeme.kind))?
      .range
      .start;

    if parse
      .errors
      .iter()
      .any(|error| error.range.start <= old_next && start <= error.range.end)
    {
      return None;
    }

    let shifted = |lexeme: &Lexeme| Lexeme {
      kind: lexeme.kind,
      range: lexeme.range.start - old_end + end
        ..lexeme.range.end - old_end + end,
    };

    if lexemes.get(first)?.range.start != start
      || lexemes[after.checked_sub(1)?].range.end != end
      || lexemes[..first] != parse.lexemes[..old_first]
      || lexemes.len() - after != parse.lexemes.len() - old_after
      || !lexemes[after..]
        .iter()
        .zip(&parse.lexemes[old_after..])
        .all(|(new, old)| *new == shifted(old))
    {
      return None;
    }

    let block = Interpreter::parse(
      self,
      text,
      lexemes[first..after].to_vec(),
      Some(production),
      (),
    )
    .0;

    if !block.errors.is_empty() {
      return None;
    }

    let next = lexemes[after..]
      .iter()
      .enumerate()
      .filter(|(_, lexeme)| !self.trivia(lexeme.kind))
      .nth(1)
      .map_or(lexemes.len(), |(index, _)| after + index + 1);

    let extended = Interpreter::parse(
      self,
      text,
      lexemes[first..next].to_vec(),
      Some(production),
      (),
    )
    .0;

    if extended
      .syntax()
      .first_child()
      .is_none_or(|child| usize::from(child.text_range().end()) != end - start)
    {
      return None;
    }

    let mut children = block.syntax().children_with_tokens();

    let child = children.next()?.into_node()?;

    if children.next().is_some()
      || child.kind() != node.kind()
      || node.ancestors().count() + height(&child) > MAX_DEPTH / 2
    {
      return None;
    }

    let shift = |offset: usize| offset - old_end + end;

    Some(Parse {
      bindings: parse
        .bindings
        .iter()
        .filter(|(offset, _)| *offset < start)
        .cloned()
        .chain(block.bindings)
        .chain(
          parse
            .bindings
            .iter()
            .filter(|(offset, _)| *offset >= old_end)
            .map(|(offset, binding)| (shift(*offset), binding.clone())),
        )
        .collect(),
      completion_bindings: parse.completion_bindings.clone(),
      completions: parse.completions.clone(),
      errors: parse
        .errors
        .iter()
        .map(|error| {
          if error.range.start < start {
            error.clone()
          } else {
            Diagnostic {
              range: shift(error.range.start)..shift(error.range.end),
              ..error.clone()
            }
          }
        })
        .collect(),
      green: node.replace_with(child.green().to_owned()),
      labels: splice(
        &parse.labels,
        &block.labels,
        start,
        &content,
        end,
        |(_, range)| range,
        |(name, _), range| (name.clone(), range),
      )?,
      lexemes: lexemes.to_vec(),
      lookahead: Vec::new(),
      site: parse.site,
      types: splice(
        &parse.types,
        &block.types,
        start,
        &content,
        end,
        |range| range,
        |_, range| range,
      )?,
    })
  }

  #[must_use]
  pub fn samples(&self) -> &[String] {
    self
      .samples
      .get_or_init(|| Sampler::new(self, 0, 8).cover().0)
  }

  fn scan(
    &self,
    text: &str,
    position: usize,
    modes: &mut Vec<usize>,
  ) -> (Lexeme, usize) {
    let rest = &text[position..];

    let mode = modes.last().copied().unwrap_or_default();

    let (found, scanned) = self.scanner.scan(rest, mode);

    let (kind, length) = found.unwrap_or_else(|| {
      (
        SyntaxKind::ERROR_TOKEN,
        rest.chars().next().map_or(0, char::len_utf8),
      )
    });

    self.transition(modes, kind);

    (
      Lexeme {
        kind,
        range: position..position + length,
      },
      position + scanned.max(length),
    )
  }

  #[must_use]
  pub fn scope(&self, kind: SyntaxKind) -> bool {
    self.scopes.contains(kind)
  }

  pub(crate) fn site(&self, text: &str) -> Option<usize> {
    Interpreter::site(self, text, self.lex(text), self.entry, ())
  }

  #[must_use]
  pub fn tables(&self) -> Option<Vec<DfaTable>> {
    self.scanner.tables()
  }

  pub(crate) fn transition(&self, modes: &mut Vec<usize>, kind: SyntaxKind) {
    match self.modes.action(kind) {
      Some(Action::Pop) if modes.len() > 1 => {
        modes.pop();
      }
      Some(Action::Push(mode)) => modes.push(mode),
      Some(Action::Pop) | None => {}
    }
  }

  #[must_use]
  pub fn tree<'a>(&'a self, parse: &'a Parse) -> DisplayTree<'a> {
    DisplayTree {
      language: self,
      parse,
    }
  }

  #[must_use]
  pub fn trivia(&self, kind: SyntaxKind) -> bool {
    kind == SyntaxKind::BOM || self.trivia.contains(kind)
  }

  #[must_use]
  pub fn valid(&self, text: &str) -> bool {
    self.parse(text).errors.is_empty()
  }

  fn word(&self, token: &TokenDeclaration) -> Option<(SyntaxKind, &Pattern)> {
    if token.annotations.has(AnnotationKind::Contextual) {
      return None;
    }

    let kind = self.kind(token.name.text)?;

    self.patterns.iter().find_map(|(other, pattern)| {
      (*other == kind && matches!(pattern, Pattern::Regex(_)))
        .then_some((kind, pattern))
    })
  }
}

fn height(node: &SyntaxNode) -> usize {
  let mut depth = 0;

  let mut height = 0;

  for event in node.preorder() {
    match event {
      WalkEvent::Enter(_) => {
        depth += 1;
        height = height.max(depth);
      }
      WalkEvent::Leave(_) => depth -= 1,
    }
  }

  height
}

fn splice<T: Clone>(
  old: &[T],
  block: &[T],
  start: usize,
  content: &Range<usize>,
  end: usize,
  range: fn(&T) -> &Range<usize>,
  with: fn(&T, Range<usize>) -> T,
) -> Option<Vec<T>> {
  if block
    .iter()
    .map(range)
    .any(|range| range.start == content.start && range.end == end)
  {
    return None;
  }

  let old_end = content.end;

  let shift = |offset: usize| {
    if offset < old_end {
      offset
    } else {
      offset - old_end + end
    }
  };

  let inside = |range: &Range<usize>| {
    start <= range.start && range.end <= old_end && range != content
  };

  Some(
    old
      .iter()
      .filter(|span| range(span).end <= start)
      .cloned()
      .chain(block.iter().cloned())
      .chain(
        old
          .iter()
          .filter(|span| range(span).end > start && !inside(range(span)))
          .map(|span| {
            let range = range(span);
            with(span, shift(range.start)..shift(range.end))
          }),
      )
      .collect(),
  )
}

impl FromStr for Language {
  type Err = Vec<Diagnostic>;

  fn from_str(source: &str) -> Result<Self, Self::Err> {
    Self::new(&Context::new(&Parser::parse(source)?))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn lex_incremental() {
    #[track_caller]
    fn case(text: &str, range: Range<usize>, replacement: &str, reused: bool) {
      let language = r#"
        grammar foo;
        token bar = /[a-z]+/;
        token baz = /"[^"]*"/;
        trivia space = /\s+/;
        Qux = (bar | baz)*;
      "#
      .parse::<Language>()
      .unwrap();

      let parse = language.parse(text);

      let edit = Edit {
        range,
        text: replacement.into(),
      };

      let mut edited = text.to_owned();

      edit.apply(&mut edited);

      let lexed = language.lex_incremental(&parse, &edit, &edited);

      assert_eq!(lexed.is_some(), reused);

      if let Some(lexed) = lexed {
        assert_eq!(lexed, language.lex_lookahead(&edited));
      }
    }

    case("foo bar baz", 8..11, "qux", true);
    case("foo bar baz", 8..8, "\"", true);
    case("foo \"bar baz", 12..12, "\"", true);
    case("\"foo bar baz", 12..12, "\"", false);
    case("foo bar", 0..0, "baz", false);
  }

  #[test]
  fn reparse_block() {
    #[track_caller]
    fn case(text: &str, range: Range<usize>, replacement: &str, reused: bool) {
      let language = r"
        grammar foo;
        kind bar: hoisted;
        token name = /[a-z]+/;
        trivia space = /\s+/;
        Items = Item*;
        Item @inline = Block @type | Word;
        Block = '{' 'do' Item* '}';
        Word = name @def(bar);
      "
      .parse::<Language>()
      .unwrap();

      let parse = language.parse(text);

      let edit = Edit {
        range,
        text: replacement.into(),
      };

      let mut edited = text.to_owned();

      edit.apply(&mut edited);

      let lexemes = language.lex(&edited);

      assert_eq!(
        language
          .reparse_block(&parse, &edit, &lexemes, &edited)
          .is_some(),
        reused,
      );

      assert_eq!(
        language.reparse(&parse, &edit, &edited),
        language.parse(&edited),
      );
    }

    case("{ do a } { do b }", 6..6, " c", true);
    case("{ do a } { do b }", 2..4, "to", false);
    case("{ do a } { do b }", 7..8, "", false);
    case("{ do a } { do { do b } }", 19..20, "c", true);
  }

  #[test]
  fn reparse_examples() {
    #[track_caller]
    fn case(grammar: &str, text: &str) {
      let language = grammar.parse::<Language>().unwrap();

      let parse = language.parse(text);

      let offsets = (0..text.len())
        .step_by(7)
        .filter(|offset| text.is_char_boundary(*offset));

      for offset in offsets {
        let end = text[offset..]
          .chars()
          .next()
          .map_or(offset, |character| offset + character.len_utf8());

        for (range, replacement) in [
          (offset..offset, " "),
          (offset..offset, "a"),
          (offset..offset, "("),
          (offset..offset, "}"),
          (offset..offset, "\""),
          (offset..end, ""),
        ] {
          let edit = Edit {
            range,
            text: replacement.into(),
          };

          let mut edited = text.to_owned();

          edit.apply(&mut edited);

          assert_eq!(
            language.reparse(&parse, &edit, &edited),
            language.parse(&edited),
            "{edit:?}",
          );
        }
      }
    }

    case(
      include_str!("../../../examples/graphql.langue"),
      include_str!("../../../examples/graphql.graphql"),
    );
    case(
      include_str!("../../../examples/graphql.langue"),
      "     type] y:[[n] [",
    );
    case(
      include_str!("../../../examples/ini.langue"),
      include_str!("../../../examples/ini.ini"),
    );
    case(
      include_str!("../../../examples/ini.langue"),
      "foobar=\n[baz]",
    );
    case(
      include_str!("../../../examples/json.langue"),
      include_str!("../../../examples/json.json"),
    );
    case(
      include_str!("../../../examples/just.langue"),
      include_str!("../../../examples/just.just"),
    );
    case(
      include_str!("../../../examples/lua.langue"),
      include_str!("../../../examples/lua.lua"),
    );
    case(
      include_str!("../../../examples/lua.langue"),
      "(6)return{} u",
    );
    case(
      include_str!("../../../examples/modules.langue"),
      include_str!("../../../examples/modules.mod"),
    );
    case(
      include_str!("../../../examples/python.langue"),
      include_str!("../../../examples/python.py"),
    );
    case(
      include_str!("../../../examples/sql.langue"),
      include_str!("../../../examples/sql.sql"),
    );
    case(
      include_str!("../../../examples/struk.langue"),
      include_str!("../../../examples/struk.struk"),
    );
    case(
      include_str!("../../../examples/toml.langue"),
      include_str!("../../../examples/toml.toml"),
    );
  }

  #[test]
  fn bindings() {
    let grammar = r"
      grammar foo;
      kind bar: hoisted;
      kind baz: hoisted;
      token qux = /[a-z]+/;
      trivia space = /\s+/;
      Quux = qux @def(bar) qux @ref(bar | baz);
    ";

    assert_tree(
      grammar,
      "a a",
      indoc! {r#"
        ROOT@0..3
          Quux@0..3
            qux@0..1 "a" [def bar]
            space@1..2 " "
            qux@2..3 "a" [ref bar | baz]
      "#},
    );
  }

  #[test]
  fn contextual() {
    let grammar = r"
      grammar foo;
      token bar = /[a-z]+/ @contextual;
      trivia space = /\s+/;
      Baz = ('qux' bar)*;
    ";

    assert_tree(
      grammar,
      "qux qux",
      indoc! {r#"
        ROOT@0..7
          Baz@0..7
            'qux'@0..3 "qux"
            space@3..4 " "
            bar@4..7 "qux"
      "#},
    );
  }

  #[test]
  fn contextual_lookahead() {
    #[track_caller]
    fn case(rule: &str, text: &str, expected: &str) {
      let grammar = format!(
        r"
          grammar foo;
          token bar = /[a-z]+/ @contextual;
          trivia space = /\s+/;
          {rule}
        "
      );

      assert_tree(&grammar, text, expected);
    }

    case(
      "Baz = | Qux: 'qux' bar | Quux: bar ':';",
      "qux:",
      indoc! {r#"
        ROOT@0..4
          Quux@0..4
            bar@0..3 "qux"
            ':'@3..4 ":"
      "#},
    );

    case(
      "Baz = | Qux: bar ';' | Quux: bar bar ';' | Corge: 'qux' ';';",
      "a qux;",
      indoc! {r#"
        ROOT@0..6
          Quux@0..6
            bar@0..1 "a"
            space@1..2 " "
            bar@2..5 "qux"
            ';'@5..6 ";"
      "#},
    );
  }

  #[test]
  fn deep() {
    #[track_caller]
    fn case(grammar: &str, text: &str, range: Range<usize>) {
      assert_eq!(
        grammar.parse::<Language>().unwrap().parse(text).errors,
        vec![Diagnostic::new("maximum nesting depth exceeded", range)],
      );
    }

    let operators = "
      grammar foo;
      token bar = /[a-z]+/;
      Baz = Qux: Baz '^' Baz @prec(2, right) | Grault: Baz '+' Baz @prec(1, left) | Quux: '-' Baz @prec(3, prefix) | Corge: bar;
    ";

    case(
      include_str!("../../../examples/json.langue"),
      &"[".repeat(100_000),
      512..513,
    );

    case(operators, &"-".repeat(100_000), 1023..1024);

    case(operators, &"a^".repeat(100_000), 2045..2046);

    case(operators, &"a+".repeat(100_000), 2045..2046);

    case(
      &format!(
        "grammar foo; Bar = '(' {}Bar?{} ')';",
        "('a' ".repeat(64),
        " | 'b')".repeat(64),
      ),
      &format!("({}", "a".repeat(64)).repeat(2000),
      66495..66496,
    );
  }

  #[test]
  fn eof() {
    let grammar = "grammar foo; token bar = /[a-z]+/; Baz = bar (';' | eof);";

    assert_tree(
      grammar,
      "a",
      indoc! {r#"
        ROOT@0..1
          Baz@0..1
            bar@0..1 "a"
      "#},
    );

    assert_tree(
      grammar,
      "a;",
      indoc! {r#"
        ROOT@0..2
          Baz@0..2
            bar@0..1 "a"
            ';'@1..2 ";"
      "#},
    );
  }

  #[test]
  fn holes() {
    #[track_caller]
    fn case(text: &str, rule: usize, expected: &str) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = / +/;
        Grault = '{' bar ':' Baz '}';
        Baz = Qux: Baz '+' Baz @prec(1, left) | Quux: '(' Baz ')' | Corge: bar;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        language.tree(&language.parse_holes(text, rule)).to_string(),
        expected,
      );
    }

    case(
      "$a + ($b)",
      1,
      indoc! {r#"
        ROOT@0..9
          Qux@0..9
            HOLE@0..2 "$a"
            space@2..3 " "
            '+'@3..4 "+"
            space@4..5 " "
            Quux@5..9
              '('@5..6 "("
              HOLE@6..8 "$b"
              ')'@8..9 ")"
      "#},
    );

    case(
      "{$a: $b}",
      0,
      indoc! {r#"
        ROOT@0..8
          Grault@0..8
            '{'@0..1 "{"
            HOLE@1..3 "$a"
            ':'@3..4 ":"
            space@4..5 " "
            HOLE@5..7 "$b"
            '}'@7..8 "}"
      "#},
    );

    case(
      "$$$a",
      1,
      indoc! {r#"
        ROOT@0..4
          ELLIPSIS@0..4 "$$$a"
      "#},
    );

    case(
      "$$a",
      1,
      indoc! {r#"
        ROOT@0..3
          Baz@0..1
            ERROR@0..1
              ERROR_TOKEN@0..1 "$"
          ERROR@1..3
            HOLE@1..3 "$a"
        error@0..1: expected one of `'('`, `bar`, found `$`
        error@1..3: expected end of file, found `$a`
      "#},
    );
  }

  #[test]
  fn immediate() {
    assert_tree(
      r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = /\s+/;
        Baz = Qux*;
        Qux = Quux: bar '(' @immediate bar ')' | Corge: bar | Grault: '(' bar ')';
      ",
      "a(b) c (d)",
      indoc! {r#"
        ROOT@0..10
          Baz@0..10
            Quux@0..4
              bar@0..1 "a"
              '('@1..2 "("
              bar@2..3 "b"
              ')'@3..4 ")"
            space@4..5 " "
            Corge@5..6
              bar@5..6 "c"
            space@6..7 " "
            Grault@7..10
              '('@7..8 "("
              bar@8..9 "d"
              ')'@9..10 ")"
      "#},
    );

    assert_tree(
      r"grammar foo; trivia bar = /\s+/; Baz = 'qux' 'quux' @immediate;",
      "qux quux",
      indoc! {r#"
        ROOT@0..8
          Baz@0..8
            'qux'@0..3 "qux"
            bar@3..4 " "
            'quux'@4..8 "quux"
        error@4..8: expected no trivia before `'quux'`
      "#},
    );
  }

  #[test]
  fn layout_errors() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = r"
        grammar foo;
        layout indent: indent;
        layout dedent: dedent;
        layout newline: newline;
        token bar = /[a-z]+/;
        trivia baz = /\s+/;
        Qux = Quux*;
        Quux = bar ':' newline indent Quux+ dedent | bar newline;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        language
          .parse(text)
          .errors
          .iter()
          .map(|error| format!(
            "{}..{}: {}",
            error.range.start, error.range.end, error.message
          ))
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case("a:\nb\n", &["3..4: expected an indented block"]);
    case(
      "a:\n    b\n  c\n",
      &["11..11: unindent does not match any outer indentation level"],
    );
    case("a\n  b\n", &["4..4: unexpected indent"]);
    case(
      "a:\n\tb\n        c\n",
      &["5..5: inconsistent use of tabs and spaces in indentation"],
    );
  }

  #[test]
  fn injections() {
    let language = r#"
      grammar foo;
      mode bar @inject(baz);
      token qux = /"/ @push(bar);
      token quux = /"/ @mode(bar) @pop;
      token corge = /[a-z]+/ @mode(bar);
      token grault = /[0-9]+/ @mode(bar);
      token garply = /[A-Z]+/ @inject(waldo);
      trivia space = / /;
      Items = (qux (corge | grault)* quux | garply)*;
    "#
    .parse::<Language>()
    .unwrap();

    let parse = language.parse(r#""ab12" CD """#);

    assert_eq!(parse.errors, Vec::new());

    assert_eq!(
      language.injections(&parse),
      vec![
        Injection {
          language: "baz".into(),
          range: 1..5,
        },
        Injection {
          language: "waldo".into(),
          range: 7..9,
        },
      ],
    );
  }

  #[test]
  fn inline() {
    let grammar = "grammar foo; Bar @inline = Baz; Baz = 'qux';";

    assert_tree(
      grammar,
      "qux",
      indoc! {r#"
        ROOT@0..3
          Baz@0..3
            'qux'@0..3 "qux"
      "#},
    );
  }

  #[test]
  fn invalid() {
    assert_eq!(
      "grammar foo; Bar = baz;".parse::<Language>().unwrap_err(),
      vec![Diagnostic {
        code: Some("undefined_name"),
        ..Diagnostic::new("undefined rule or token `baz`", 19..22).help(
          "define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`",
        )
      }],
    );
  }

  #[test]
  fn lex() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        token baz = /[a-z]+/;
        token qux = /z*/;
        trivia quux = /\s+/;
        Corge = 'fn' '\'' bar baz qux;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        language
          .lex(text)
          .iter()
          .map(|lexeme| {
            format!(
              "{}{}@{}..{}",
              language.name(lexeme.kind),
              if language.trivia(lexeme.kind) {
                "~"
              } else {
                ""
              },
              lexeme.range.start,
              lexeme.range.end,
            )
          })
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case("", &[]);
    case("fn", &["'fn'@0..2"]);
    case("fnx", &["bar@0..3"]);
    case("a b", &["bar@0..1", "quux~@1..2", "bar@2..3"]);
    case("'", &[r"'\''@0..1"]);
    case("é", &["ERROR_TOKEN@0..2"]);
    case("\u{feff}fn", &["BOM~@0..3", "'fn'@3..5"]);
  }

  #[test]
  fn lexes_as() {
    let language = r"
      grammar foo;
      mode bar;
      token open = /</ @push(bar);
      token baz = /[a-z]+/ @mode(bar);
      Qux = open baz;
    "
    .parse::<Language>()
    .unwrap();

    assert!(language.lexes_as("foo", language.kind("baz").unwrap()));
  }

  #[test]
  fn messages() {
    let mut language = "
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = / +/;
      Baz = 'let' bar ';';
    "
    .parse::<Language>()
    .unwrap();

    assert_eq!(
      language.messages(indoc! {"
        # Baz
        > let
        expected a name after `let`

        > let a;
        foo

        > let a
        bar

        > let b
        baz

        > let c
      "}),
      vec![
        Diagnostic::new("`let a;` does not reach an error", 41..53),
        Diagnostic::new("`let b` reaches the same error as `let a`", 68..79),
        Diagnostic::new(
          "message entries need an input line starting with `>` and a message",
          81..88,
        ),
      ],
    );

    assert_eq!(
      language.parse("let ;").errors,
      vec![Diagnostic::new("expected a name after `let`", 4..5)],
    );
  }

  #[test]
  fn modes() {
    let grammar = r"
      grammar foo;
      mode bar;
      token baz = /[a-z]+/;
      token open = /</ @push(bar);
      token close = />/ @mode(bar) @pop;
      token qux = /[^>]+/ @mode(bar);
      Quux = (baz | open qux close)*;
    ";

    assert_tree(
      grammar,
      "a<b c>d",
      indoc! {r#"
        ROOT@0..7
          Quux@0..7
            baz@0..1 "a"
            open@1..2 "<"
            qux@2..5 "b c"
            close@5..6 ">"
            baz@6..7 "d"
      "#},
    );
  }

  #[test]
  fn operator_lookahead() {
    let grammar = "
      grammar foo;
      token bar = /[a-z]+/;
      Baz =
        | Qux: Baz '?' Baz ':' Baz @prec(1, right)
        | Quux: Baz '?' @prec(2, postfix)
        | Corge: bar;
    ";

    assert_tree(
      grammar,
      "a?",
      indoc! {r#"
        ROOT@0..2
          Quux@0..2
            Corge@0..1
              bar@0..1 "a"
            '?'@1..2 "?"
      "#},
    );
  }

  #[test]
  fn parse() {
    let grammar = r"
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = /\s+/;
      Baz = Qux* ';';
      Qux = Corge: '(' bar ')' | Grault: bar;
    ";

    assert_tree(
      grammar,
      "(a) b;",
      indoc! {r#"
        ROOT@0..6
          Baz@0..6
            Corge@0..3
              '('@0..1 "("
              bar@1..2 "a"
              ')'@2..3 ")"
            space@3..4 " "
            Grault@4..5
              bar@4..5 "b"
            ';'@5..6 ";"
      "#},
    );

    assert_tree(
      grammar,
      "(a b;",
      indoc! {r#"
        ROOT@0..5
          Baz@0..5
            Corge@0..2
              '('@0..1 "("
              bar@1..2 "a"
            space@2..3 " "
            Grault@3..4
              bar@3..4 "b"
            ';'@4..5 ";"
        error@3..4: expected `')'`, found `bar` `b`
      "#},
    );

    assert_tree(
      grammar,
      "a ) b;",
      indoc! {r#"
        ROOT@0..6
          Baz@0..6
            Grault@0..1
              bar@0..1 "a"
            space@1..2 " "
            ERROR@2..3
              ')'@2..3 ")"
            space@3..4 " "
            Grault@4..5
              bar@4..5 "b"
            ';'@5..6 ";"
        error@2..3: expected one of `';'`, `'('`, `bar`, found `)`
      "#},
    );

    assert_tree(
      grammar,
      "a; b",
      indoc! {r#"
        ROOT@0..4
          Baz@0..2
            Grault@0..1
              bar@0..1 "a"
            ';'@1..2 ";"
          space@2..3 " "
          ERROR@3..4
            bar@3..4 "b"
        error@3..4: expected end of file, found `bar` `b`
      "#},
    );
  }

  #[test]
  fn plus() {
    let language = r"
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = /\s+/;
      Baz = Qux+ ';';
      Qux = (bar ':')* bar;
    "
    .parse::<Language>()
    .unwrap();

    assert_eq!(language.parse("a b;").errors, Vec::new());
  }

  #[test]
  fn precedence() {
    let grammar = "
      grammar foo;
      token bar = /[a-z]+/;
      Baz =
        | Qux: Baz '+' Baz @prec(1, left)
        | Quux: Baz '*' Baz @prec(2, left)
        | Corge: Baz '^' Baz @prec(3, right)
        | Garply: '-' Baz @prec(4, prefix)
        | Waldo: Baz '!' @prec(5, postfix)
        | Grault: bar;
    ";

    assert_tree(
      grammar,
      "a+b*c",
      indoc! {r#"
        ROOT@0..5
          Qux@0..5
            Grault@0..1
              bar@0..1 "a"
            '+'@1..2 "+"
            Quux@2..5
              Grault@2..3
                bar@2..3 "b"
              '*'@3..4 "*"
              Grault@4..5
                bar@4..5 "c"
      "#},
    );

    assert_tree(
      grammar,
      "a+b+c",
      indoc! {r#"
        ROOT@0..5
          Qux@0..5
            Qux@0..3
              Grault@0..1
                bar@0..1 "a"
              '+'@1..2 "+"
              Grault@2..3
                bar@2..3 "b"
            '+'@3..4 "+"
            Grault@4..5
              bar@4..5 "c"
      "#},
    );

    assert_tree(
      grammar,
      "a^b^c",
      indoc! {r#"
        ROOT@0..5
          Corge@0..5
            Grault@0..1
              bar@0..1 "a"
            '^'@1..2 "^"
            Corge@2..5
              Grault@2..3
                bar@2..3 "b"
              '^'@3..4 "^"
              Grault@4..5
                bar@4..5 "c"
      "#},
    );

    assert_tree(
      grammar,
      "-a*b",
      indoc! {r#"
        ROOT@0..4
          Quux@0..4
            Garply@0..2
              '-'@0..1 "-"
              Grault@1..2
                bar@1..2 "a"
            '*'@2..3 "*"
            Grault@3..4
              bar@3..4 "b"
      "#},
    );

    assert_tree(
      grammar,
      "-a!",
      indoc! {r#"
        ROOT@0..3
          Garply@0..3
            '-'@0..1 "-"
            Waldo@1..3
              Grault@1..2
                bar@1..2 "a"
              '!'@2..3 "!"
      "#},
    );
  }

  #[test]
  fn quote() {
    #[track_caller]
    fn case(
      grammar: &str,
      template: &str,
      splices: &[(&str, &str)],
      kind: &str,
      expected: Option<&str>,
    ) {
      let language = grammar.parse::<Language>().unwrap();

      let kind = language.kind(kind).unwrap();

      let splices = splices
        .iter()
        .map(|(name, text)| (*name, (*text).to_owned()))
        .collect::<Vec<(&str, String)>>();

      assert_eq!(
        language
          .quote(template, &splices, |node| {
            (node.kind() == kind).then(|| node.to_string())
          })
          .as_deref(),
        expected,
      );
    }

    let grammar = r"
      grammar foo;
      token bar = /[a-z]+/;
      token baz = /[0-9]+/;
      trivia space = /\s+/;
      Qux = Corge* ';';
      Corge = Grault: bar '{' '}' | Garply: bar | Waldo;
      Waldo @inline = '(' Fred ')';
      Fred = Plugh: '(' Fred ')' | Xyzzy: baz;
    ";

    case(grammar, "a", &[], "Garply", Some("a"));
    case(grammar, "($a1)", &[("a1", "1")], "Plugh", Some("(1)"));
    case(grammar, "((1))", &[], "Plugh", Some("((1))"));
    case(
      include_str!("../../../examples/python.langue"),
      "a",
      &[],
      "Arguments",
      Some("a"),
    );
  }

  #[test]
  fn regex_keywords() {
    #[track_caller]
    fn case(language: &Language, token: &TokenDeclaration, expected: &[&str]) {
      assert_eq!(
        language
          .regex_keywords(token)
          .into_iter()
          .map(|kind| language.name(kind))
          .collect::<Vec<&str>>(),
        expected,
      );
    }

    let grammar = Parser::parse(
      "grammar foo; token bar = /(?i)bar/; token baz = /[a-z]+/; token qux = /[A-Za-z]+/; token quux = /quux/; Corge = bar baz qux quux;",
    )
    .unwrap();

    let context = Context::new(&grammar);

    let language = Language::new(&context).unwrap();

    case(&language, &grammar.tokens[0], &[]);
    case(&language, &grammar.tokens[1], &[]);
    case(&language, &grammar.tokens[2], &["bar"]);
  }

  #[test]
  fn samples() {
    let language = "grammar foo; token bar = /[a-z]+/; Baz = bar;"
      .parse::<Language>()
      .unwrap();

    assert_eq!(language.samples(), Sampler::new(&language, 0, 8).cover().0);

    assert!(std::ptr::eq(language.samples(), language.samples()));
  }

  #[test]
  fn tables() {
    let language = "grammar foo; token bar = /a/; Baz = bar;"
      .parse::<Language>()
      .unwrap();

    let bar = language.kind("bar");

    assert_eq!(
      language.tables(),
      Some(vec![DfaTable {
        accepts: vec![None, None, None, bar],
        classes: (0..=u8::MAX)
          .map(|byte| match byte {
            0..b'a' => 0,
            b'a' => 1,
            _ => 2,
          })
          .collect(),
        ends: vec![None, None, bar, None],
        matches: vec![
          Vec::new(),
          Vec::new(),
          bar.into_iter().collect(),
          Vec::new()
        ],
        transitions: vec![
          vec![0, 0, 0],
          vec![0, 2, 0],
          vec![3, 3, 3],
          vec![0, 0, 0],
        ],
      }]),
    );
  }
}
