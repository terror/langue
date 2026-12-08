use super::*;

pub(crate) struct GbnfCompiler {
  atoms: Vec<hir::ClassUnicode>,
  closing: Vec<String>,
  dfa: Option<GbnfDfa>,
  entry: Option<usize>,
  expanded: HashSet<usize>,
  pendings: Vec<(u64, BTreeMap<usize, u64>)>,
  recursions: Vec<(GbnfNode, usize)>,
  requested: BTreeSet<(usize, u64, u64)>,
  pub(crate) restricted: BTreeMap<String, String>,
  rules: Vec<(String, GbnfNode)>,
  pub(crate) separated: bool,
  summaries: Vec<GbnfSummary>,
  terminals: Vec<GbnfTerminal>,
  pub(crate) trivia: Vec<String>,
}

impl GbnfCompiler {
  const BARE: u64 = 1 << 63;

  const END: u64 = 1;

  fn all(&self) -> u64 {
    u64::MAX >> (u64::BITS as usize - self.atoms.len())
  }

  fn alternatives(
    &mut self,
    node: &GbnfNode,
    first: u64,
    right: u64,
  ) -> Vec<LarkExpression> {
    let choices = match node {
      GbnfNode::Choice(choices) => choices.as_slice(),
      node => slice::from_ref(node),
    };

    choices
      .iter()
      .map(|choice| self.compile(choice, first, right).expression)
      .filter(|expression| *expression != LarkExpression::Never)
      .collect()
  }

  fn analyze(&mut self) {
    loop {
      let mut changed = false;

      for rule in 0..self.rules.len() {
        let summary = self.summary(&self.rules[rule].1);

        if summary != self.summaries[rule] {
          self.summaries[rule] = summary;
          changed = true;
        }
      }

      if !changed {
        break;
      }
    }
  }

  fn ascii(dfa: &GbnfDfa, groups: &[(GbnfConflict, Vec<usize>)]) -> bool {
    let ends = groups
      .iter()
      .flat_map(|(_, ends)| ends.iter().copied())
      .collect::<Vec<usize>>();

    let live = dfa.live(&ends);

    dfa.edges.iter().enumerate().all(|(state, row)| {
      !live[state] || row[0x80..].iter().flatten().all(|&next| !live[next])
    })
  }

  fn atoms(follows: &[hir::ClassUnicode]) -> Vec<hir::ClassUnicode> {
    let mut atoms =
      vec![hir::ClassUnicode::new([hir::ClassUnicodeRange::new(
        '\0',
        char::MAX,
      )])];

    for follow in follows {
      if follow.ranges().is_empty() {
        continue;
      }

      atoms = atoms
        .into_iter()
        .flat_map(|atom| {
          let mut inside = atom.clone();
          inside.intersect(follow);

          let mut outside = atom;
          outside.difference(follow);

          [inside, outside]
        })
        .filter(|atom| !atom.ranges().is_empty())
        .collect();
    }

    iter::once(hir::ClassUnicode::empty())
      .chain(atoms)
      .collect()
  }

  fn bare(right: u64) -> Option<u64> {
    (right & Self::BARE != 0).then_some(right & !Self::BARE)
  }

  fn begin(hir: &hir::Hir, class: &hir::ClassUnicode) -> hir::Hir {
    let blocks = hir
      .blocks()
      .into_iter()
      .filter_map(|mut block| {
        block.intersect(class);

        let start = block.ranges().first()?.start();

        Some(hir::Hir::concat(vec![
          hir::Hir::class(hir::Class::Unicode(block)),
          hir.derivative(start),
        ]))
      })
      .collect::<Vec<hir::Hir>>();

    hir::Hir::alternation(blocks)
  }

  fn boundary(
    &mut self,
    text: LarkExpression,
    conflicts: u64,
    rest: &[GbnfNode],
    right: u64,
    context: u64,
  ) -> LarkExpression {
    let (direct, pending) = self.split(conflicts, rest, context);

    let allowed = context & !direct | pending;

    if matches!(rest.first(), Some(GbnfNode::Immediate(_))) {
      let adjacent = self.sequence(rest, allowed, right);
      return LarkExpression::sequence(vec![text, adjacent.expression]);
    }

    if let Some(class) = Self::bare(right) {
      let parts = self.sequence(rest, self.all(), right);

      let separated = if context & conflicts == 0 {
        LarkExpression::sequence(vec![self.ws(), parts.expression])
      } else if context & !direct == 0 {
        LarkExpression::sequence(vec![self.separator(), parts.expression])
      } else {
        let adjacent = self.sequence(rest, allowed, right);

        Self::merge(vec![
          LarkExpression::sequence(vec![self.separator(), parts.expression]),
          adjacent.expression,
        ])
      };

      return LarkExpression::sequence(vec![
        text,
        GbnfParts::new(separated, parts.empty && conflicts == class).optional(),
      ]);
    }

    let following = self.sequence(rest, self.all(), right).optional();

    if context & conflicts == 0 {
      return LarkExpression::sequence(vec![text, self.ws(), following]);
    }

    if context & !direct == 0 {
      return LarkExpression::sequence(vec![text, self.separator(), following]);
    }

    let parts = self.sequence(rest, allowed, right);

    let adjacent =
      GbnfParts::new(parts.expression, parts.empty && right & conflicts == 0)
        .optional();

    let separated = LarkExpression::sequence(vec![self.separator(), following]);

    LarkExpression::sequence(vec![text, Self::merge(vec![separated, adjacent])])
  }

  fn class(&self, mask: u64) -> hir::ClassUnicode {
    let mut class = hir::ClassUnicode::empty();

    for (atom, atoms) in self.atoms.iter().enumerate() {
      if mask & 1 << atom != 0 {
        class.union(atoms);
      }
    }

    class
  }

  fn collides(
    combined: &GbnfDfa,
    dfas: &[Option<GbnfDfa>],
    successors: &[BTreeSet<usize>],
    starts: Vec<(usize, usize, usize)>,
  ) -> bool {
    let mut seen = starts
      .iter()
      .copied()
      .collect::<HashSet<(usize, usize, usize)>>();

    let mut pending = starts;

    while let Some((state, token, position)) = pending.pop() {
      if combined.complete[state] {
        return true;
      }

      let Some(dfa) = &dfas[token] else {
        continue;
      };

      let tokens = if dfa.complete[position] {
        successors[token].iter().map(|&next| (next, 0)).collect()
      } else {
        Vec::new()
      };

      for byte in 0..=usize::from(u8::MAX) {
        let Some(next) = combined.edges[state][byte] else {
          continue;
        };

        let continuations = iter::once((token, position))
          .chain(tokens.iter().copied())
          .filter_map(|(token, position)| {
            let dfa = dfas[token].as_ref()?;
            Some((next, token, dfa.edges[position][byte]?))
          });

        for item in continuations {
          if seen.insert(item) {
            pending.push(item);
          }
        }
      }
    }

    false
  }

  fn compile(&mut self, node: &GbnfNode, first: u64, right: u64) -> GbnfParts {
    match node {
      GbnfNode::Choice(choices) => {
        let parts = choices
          .iter()
          .map(|choice| self.compile(choice, first, right))
          .collect::<Vec<GbnfParts>>();

        GbnfParts::new(
          Self::merge(
            parts.iter().map(|parts| parts.expression.clone()).collect(),
          ),
          parts.iter().any(|parts| parts.empty),
        )
      }
      GbnfNode::Empty => GbnfParts::new(LarkExpression::Never, true),
      GbnfNode::Never => GbnfParts::new(LarkExpression::Never, false),
      GbnfNode::Repetition { node, operator } => {
        self.repetition(node, operator, first, right)
      }
      GbnfNode::Rule(rule) => self.reference(*rule, first, right),
      GbnfNode::Sequence(elements) => self.sequence(elements, first, right),
      GbnfNode::Immediate(terminal) | GbnfNode::Terminal(terminal) => {
        self.terminal(*terminal, &[], first, right, right)
      }
    }
  }

  fn completes(
    combined: &GbnfDfa,
    dfas: &[Option<GbnfDfa>],
    successors: &[BTreeSet<usize>],
    trivial: &[usize],
    starts: &[(usize, usize, usize)],
  ) -> Option<BTreeMap<usize, BTreeSet<usize>>> {
    let mut completes = BTreeMap::<usize, BTreeSet<usize>>::new();

    for &(state, token, position) in starts {
      if trivial.contains(&token) {
        if Self::collides(
          combined,
          dfas,
          successors,
          vec![(state, token, position)],
        ) {
          return None;
        }

        continue;
      }

      let Some(dfa) = &dfas[token] else {
        continue;
      };

      let mut seen = HashSet::from([(state, position)]);

      let mut pending = vec![(state, position)];

      while let Some((state, position)) = pending.pop() {
        if combined.complete[state] {
          return None;
        }

        if dfa.complete[position] {
          completes.entry(token).or_default().insert(state);
        }

        for byte in 0..=usize::from(u8::MAX) {
          let (Some(state), Some(position)) =
            (combined.edges[state][byte], dfa.edges[position][byte])
          else {
            continue;
          };

          if seen.insert((state, position)) {
            pending.push((state, position));
          }
        }
      }
    }

    Some(completes)
  }

  fn conflict(
    combined: &GbnfDfa,
    dfas: &[Option<GbnfDfa>],
    successors: &[BTreeSet<usize>],
    trivial: &[usize],
    terminal: usize,
    end: usize,
  ) -> GbnfConflict {
    let follow = |state: usize, token: usize, byte: u8| {
      successors[token]
        .iter()
        .filter_map(|&successor| {
          let position = dfas[successor].as_ref()?.edges[0][usize::from(byte)]?;
          Some((state, successor, position))
        })
        .collect::<Vec<(usize, usize, usize)>>()
    };

    let mut conflict = GbnfConflict::default();

    for byte in 0..=u8::MAX {
      let Some(state) = combined.edges[end][usize::from(byte)] else {
        continue;
      };

      let starts = follow(state, terminal, byte);

      if !Self::collides(combined, dfas, successors, starts.clone()) {
        continue;
      }

      let completes = if trivial.contains(&terminal) {
        None
      } else {
        Self::completes(combined, dfas, successors, trivial, &starts)
      };

      let Some(completes) = completes else {
        conflict.direct.push(byte);
        continue;
      };

      conflict.indirect.push(byte);

      for (token, states) in completes {
        for next in 0..=u8::MAX {
          let starts = states
            .iter()
            .filter_map(|&state| combined.edges[state][usize::from(next)])
            .flat_map(|state| follow(state, token, next))
            .collect::<Vec<(usize, usize, usize)>>();

          if Self::collides(combined, dfas, successors, starts) {
            conflict.second.entry(token).or_default().insert(next);
          }
        }
      }
    }

    conflict
  }

  fn conflicts(
    combined: &GbnfDfa,
    patterns: &[String],
    successors: &[BTreeSet<usize>],
    excluded: &[BTreeSet<usize>],
    trivial: &[usize],
  ) -> Vec<Vec<(GbnfConflict, Vec<usize>)>> {
    let dfas = patterns
      .iter()
      .map(|pattern| GbnfDfa::new(slice::from_ref(pattern)))
      .collect::<Vec<Option<GbnfDfa>>>();

    let mut conflicts = Vec::new();

    for (terminal, excluded) in excluded.iter().enumerate() {
      let mut groups = BTreeMap::<GbnfConflict, Vec<usize>>::new();

      for (end, matches) in combined.matches.iter().enumerate() {
        if !matches.contains(&terminal)
          || matches.iter().any(|other| excluded.contains(other))
        {
          continue;
        }

        let conflict =
          Self::conflict(combined, &dfas, successors, trivial, terminal, end);

        groups.entry(conflict).or_default().push(end);
      }

      conflicts.push(groups.into_iter().collect());
    }

    conflicts
  }

  fn deferred(&self, summary: &GbnfSummary, context: u64) -> bool {
    summary.last.iter().any(|last| {
      self
        .pending(*last)
        .is_some_and(|(indirect, _)| indirect & context != 0)
    })
  }

  fn delimit(
    &mut self,
    index: usize,
    trivial: &[usize],
    conflicts: &hir::ClassUnicode,
    leading: &hir::ClassUnicode,
  ) {
    let text = self.terminals[index].text.clone();

    let mut allowed = conflicts.clone();

    allowed.negate();

    let mut adjacent = allowed.clone();

    adjacent.intersect(leading);

    if conflicts.ranges().is_empty() || !adjacent.ranges().is_empty() {
      self.trivia.push(text);
      return;
    }

    self.closing.push(text.clone());

    let followers = trivial
      .iter()
      .filter_map(|&other| {
        let hir = self.terminals[other].hir.as_ref()?;
        Some(Self::begin(hir, &allowed)).filter(|hir| !hir.fails())
      })
      .collect::<Vec<hir::Hir>>();

    let Ok(Some(follower)) =
      GbnfGrammar::subtract(&hir::Hir::alternation(followers), &[])
    else {
      return;
    };

    let name = format!("f{}", &text[1..]);

    self.restricted.insert(name.clone(), follower);

    self.trivia.push(format!("{text} {name}"));
  }

  fn encode(&mut self, conflict: &GbnfConflict, split: bool) -> u64 {
    let direct = self.mask(&Self::leads(&conflict.direct));

    let indirect = self.mask(&Self::leads(&conflict.indirect));

    if !split || indirect == 0 {
      return direct | indirect;
    }

    let second = conflict
      .second
      .iter()
      .map(|(token, bytes)| {
        let bytes = bytes.iter().copied().collect::<Vec<u8>>();
        (*token, self.mask(&Self::leads(&bytes)))
      })
      .collect::<BTreeMap<usize, u64>>();

    let pending = (indirect, second);

    let index = self
      .pendings
      .iter()
      .position(|other| *other == pending)
      .unwrap_or(self.pendings.len());

    let bit = self.atoms.len() + index;

    if bit >= Self::BARE.trailing_zeros() as usize {
      return direct | indirect;
    }

    if index == self.pendings.len() {
      self.pendings.push(pending);
    }

    direct | indirect | 1 << bit
  }

  fn leads(bytes: &[u8]) -> hir::ClassUnicode {
    hir::ClassUnicode::new(bytes.iter().filter_map(|&byte| {
      let (start, end) = match byte {
        0x00..=0x7F => (u32::from(byte), u32::from(byte)),
        0xC2..=0xDF => {
          let start = u32::from(byte & 0x1F) << 6;
          (start, start + 0x3F)
        }
        0xE0..=0xEF => {
          let start = u32::from(byte & 0x0F) << 12;
          (start.max(0x800), start + 0xFFF)
        }
        0xF0..=0xF4 => {
          let start = u32::from(byte & 0x07) << 18;
          (start.max(0x1_0000), (start + 0x3_FFFF).min(0x10_FFFF))
        }
        _ => return None,
      };

      Some(hir::ClassUnicodeRange::new(
        char::from_u32(start)?,
        char::from_u32(end).or(char::from_u32(0xD7FF))?,
      ))
    }))
  }

  fn lower(&self, expression: &Expression, end: bool) -> GbnfNode {
    match expression {
      Expression::Annotated {
        expression: inner, ..
      } => match self.lower(inner, end) {
        GbnfNode::Terminal(terminal) if expression.immediate().is_some() => {
          GbnfNode::Immediate(terminal)
        }
        node => node,
      },
      Expression::Field { expression, .. } => self.lower(expression, end),
      Expression::Choice(expressions) => GbnfNode::Choice(
        expressions
          .iter()
          .map(|expression| self.lower(expression, end))
          .collect(),
      ),
      Expression::Eof(_) if end => GbnfNode::Empty,
      Expression::Eof(_) => GbnfNode::Never,
      Expression::Literal(token) => {
        self.terminal_node(&quote(&token.unescape(), '"'))
      }
      Expression::Name(token) => {
        let rule = GbnfGrammar::name("r", token.text);

        match self.rules.iter().position(|(name, _)| *name == rule) {
          Some(rule) => GbnfNode::Rule(rule),
          None => self.terminal_node(&GbnfGrammar::name("t", token.text)),
        }
      }
      Expression::Repetition {
        expression,
        operator,
      } => GbnfNode::Repetition {
        node: Box::new(self.lower(expression, false)),
        operator: match operator.text {
          "+" => "+",
          "?" => "?",
          _ => "*",
        },
      },
      Expression::Sequence(expressions) => GbnfNode::Sequence(
        expressions
          .iter()
          .enumerate()
          .map(|(i, expression)| {
            self.lower(expression, end && i + 1 == expressions.len())
          })
          .collect(),
      ),
    }
  }

  fn markers(&self) -> u64 {
    !self.all() & !Self::BARE
  }

  fn mask(&self, class: &hir::ClassUnicode) -> u64 {
    self
      .atoms
      .iter()
      .enumerate()
      .filter(|(_, atom)| {
        let mut atom = (*atom).clone();
        atom.intersect(class);
        !atom.ranges().is_empty()
      })
      .fold(0, |mask, (atom, _)| mask | 1 << atom)
  }

  fn merge(expressions: Vec<LarkExpression>) -> LarkExpression {
    let mut expressions = expressions
      .into_iter()
      .filter(|expression| *expression != LarkExpression::Never)
      .collect::<Vec<LarkExpression>>();

    if expressions.len() == 1 {
      expressions.remove(0)
    } else {
      LarkExpression::choice(&expressions)
    }
  }

  pub(crate) fn new(compilation: &Compilation) -> Self {
    let grammar = compilation.context.grammar();

    let literals = compilation
      .language
      .literals()
      .map(str::to_string)
      .collect::<Vec<String>>();

    let patterns = grammar
      .tokens
      .iter()
      .map(|token| token.regex.contents().to_string())
      .chain(literals.iter().map(|literal| regex_syntax::escape(literal)))
      .collect::<Vec<String>>();

    let mut compiler = Self {
      atoms: Vec::new(),
      closing: Vec::new(),
      dfa: None,
      entry: None,
      expanded: HashSet::new(),
      pendings: Vec::new(),
      recursions: Vec::new(),
      requested: BTreeSet::new(),
      restricted: BTreeMap::new(),
      rules: Vec::new(),
      separated: false,
      summaries: Vec::new(),
      terminals: Vec::new(),
      trivia: Vec::new(),
    };

    let mut firsts = Vec::new();

    for token in &grammar.tokens {
      let hir = regex_syntax::parse(token.regex.contents()).ok();

      let mut first = hir::ClassUnicode::empty();

      for class in hir.iter().flat_map(HirExt::leading) {
        first.union(&class);
      }

      firsts.push(first);

      compiler.terminals.push(GbnfTerminal {
        conflicts: 0,
        first: 0,
        hir,
        keywords: GbnfGrammar::keywords(compilation, token),
        text: GbnfGrammar::name("t", token.name.text),
        variants: Vec::new(),
      });
    }

    for literal in &literals {
      firsts.push(hir::ClassUnicode::new(
        literal
          .chars()
          .next()
          .map(|first| hir::ClassUnicodeRange::new(first, first)),
      ));

      compiler.terminals.push(GbnfTerminal {
        conflicts: 0,
        first: 0,
        hir: None,
        keywords: Vec::new(),
        text: quote(literal, '"'),
        variants: Vec::new(),
      });
    }

    for rule in &grammar.rules {
      compiler
        .rules
        .push((GbnfGrammar::name("r", rule.name.text), GbnfNode::Never));

      if rule.alternatives.iter().any(Alternative::operator) {
        compiler
          .rules
          .push((GbnfGrammar::name("o", rule.name.text), GbnfNode::Never));
      }
    }

    let mut index = 0;

    for rule in &grammar.rules {
      let end = grammar
        .entry()
        .is_some_and(|entry| entry.name.text == rule.name.text);

      if end {
        compiler.entry = Some(index);
      }

      let operands = rule
        .alternatives
        .iter()
        .filter(|alternative| !alternative.operator())
        .map(|alternative| compiler.lower(&alternative.expression, end))
        .collect::<Vec<GbnfNode>>();

      if !rule.alternatives.iter().any(Alternative::operator) {
        compiler.rules[index].1 = GbnfNode::Choice(operands);
        index += 1;
        continue;
      }

      let operand = GbnfNode::Rule(index + 1);

      compiler.rules[index].1 = GbnfNode::Sequence(vec![
        operand.clone(),
        GbnfNode::Repetition {
          node: Box::new(GbnfNode::Sequence(vec![
            compiler.operators(rule, &[Fixity::Left, Fixity::Right]),
            operand,
          ])),
          operator: "*",
        },
      ]);

      compiler.rules[index + 1].1 = GbnfNode::Sequence(vec![
        GbnfNode::Repetition {
          node: Box::new(compiler.operators(rule, &[Fixity::Prefix])),
          operator: "*",
        },
        GbnfNode::Choice(operands),
        GbnfNode::Repetition {
          node: Box::new(compiler.operators(rule, &[Fixity::Postfix])),
          operator: "*",
        },
      ]);

      index += 2;
    }

    let excluded = (0..patterns.len())
      .map(|pattern| {
        let Some(token) = grammar.tokens.get(pattern) else {
          return BTreeSet::new();
        };

        let literals = if token.annotations.has(AnnotationKind::Contextual) {
          0..0
        } else {
          grammar.tokens.len()..patterns.len()
        };

        (0..pattern).chain(literals).collect()
      })
      .collect::<Vec<BTreeSet<usize>>>();

    let dfa = GbnfDfa::new(&patterns);

    let trivial = grammar
      .tokens
      .iter()
      .enumerate()
      .filter(|(_, token)| token.trivia)
      .map(|(index, _)| index)
      .collect::<Vec<usize>>();

    let mut successors = compiler.successors();

    for (index, successors) in successors.iter_mut().enumerate() {
      if trivial.contains(&index) {
        successors.extend(0..patterns.len());
      } else {
        successors.extend(trivial.iter().copied());
      }
    }

    let groups = match &dfa {
      Some(dfa) => {
        Self::conflicts(dfa, &patterns, &successors, &excluded, &trivial)
      }
      None => vec![Vec::new(); patterns.len()],
    };

    let mut leading = hir::ClassUnicode::empty();

    for (index, first) in firsts.iter().enumerate() {
      if !trivial.contains(&index) {
        leading.union(first);
      }
    }

    for &index in &trivial {
      let mut conflicts = hir::ClassUnicode::empty();

      for (conflict, _) in &groups[index] {
        conflicts.union(&Self::leads(&conflict.direct));
        conflicts.union(&Self::leads(&conflict.indirect));
      }

      compiler.delimit(index, &trivial, &conflicts, &leading);
    }

    let combined = groups
      .iter()
      .flatten()
      .map(|(conflict, _)| {
        Self::leads(&[conflict.direct.as_slice(), &conflict.indirect].concat())
      })
      .collect::<Vec<hir::ClassUnicode>>();

    let refined = groups
      .iter()
      .flatten()
      .flat_map(|(conflict, _)| {
        [conflict.direct.clone(), conflict.indirect.clone()]
          .into_iter()
          .chain(
            conflict
              .second
              .values()
              .map(|bytes| bytes.iter().copied().collect::<Vec<u8>>()),
          )
          .map(|bytes| Self::leads(&bytes))
          .collect::<Vec<hir::ClassUnicode>>()
      })
      .collect::<Vec<hir::ClassUnicode>>();

    let limit = u64::BITS as usize;

    let atoms = Self::atoms(&refined);

    let split = atoms.len() < limit;

    compiler.atoms = if split {
      atoms
    } else {
      Some(Self::atoms(&combined))
        .filter(|atoms| atoms.len() < limit)
        .unwrap_or_else(|| Self::atoms(&[]))
    };

    let infinite = grammar
      .tokens
      .iter()
      .enumerate()
      .filter(|(_, token)| {
        regex_syntax::parse(token.regex.contents())
          .ok()
          .and_then(|hir| GbnfGrammar::strings(&hir))
          .is_none()
      })
      .map(|(index, _)| index)
      .collect::<BTreeSet<usize>>();

    for (index, (groups, first)) in groups.into_iter().zip(&firsts).enumerate()
    {
      let ascii = dfa.as_ref().is_some_and(|dfa| Self::ascii(dfa, &groups));

      let shadowed = dfa.as_ref().is_some_and(|dfa| {
        dfa.matches.iter().any(|matches| {
          matches.contains(&index)
            && matches.iter().any(|other| {
              excluded[index].contains(other) && infinite.contains(other)
            })
        })
      });

      let mut merged = BTreeMap::<u64, Vec<usize>>::new();

      for (conflict, ends) in groups {
        let mask = compiler.encode(&conflict, split);
        merged.entry(mask).or_default().extend(ends);
      }

      let conflicts = merged.keys().fold(0, |conflicts, mask| conflicts | mask);

      let count = merged.len();

      let variants = if (merged.len() > 1 || shadowed) && ascii {
        merged.into_iter().collect()
      } else {
        Vec::new()
      };

      compiler.terminals[index].conflicts = if variants.is_empty() && count > 1
      {
        conflicts & compiler.all()
      } else {
        conflicts
      };
      compiler.terminals[index].first = compiler.mask(first);
      compiler.terminals[index].variants = variants;
    }

    compiler.dfa = dfa;

    compiler.summaries = vec![GbnfSummary::default(); compiler.rules.len()];

    compiler
  }

  fn operators(&self, rule: &Rule, fixities: &[Fixity]) -> GbnfNode {
    GbnfNode::Choice(
      rule
        .alternatives
        .iter()
        .filter_map(|alternative| {
          let (fixity, _) = alternative.precedence()?;

          if !fixities.contains(&fixity) {
            return None;
          }

          let elements = fixity
            .operator(alternative.expression.elements(), rule.name.text)?;

          Some(GbnfNode::Sequence(
            elements
              .iter()
              .map(|element| self.lower(element, false))
              .collect(),
          ))
        })
        .collect(),
    )
  }

  fn partition(
    &mut self,
    head: &GbnfNode,
    context: u64,
  ) -> (BTreeMap<u64, Vec<GbnfNode>>, Vec<GbnfNode>) {
    let mut singles = BTreeMap::<u64, Vec<GbnfNode>>::new();

    let mut others = Vec::new();

    let mut pending = vec![head.clone()];

    while let Some(node) = pending.pop() {
      let summary = self.summary(&node);

      if let Some(class) = summary.class() {
        singles.entry(class).or_default().push(node);
        continue;
      }

      if matches!(node, GbnfNode::Immediate(_) | GbnfNode::Terminal(_))
        && self.deferred(&summary, context)
      {
        for class in summary.last {
          singles.entry(class).or_default().push(node.clone());
        }

        continue;
      }

      match node {
        GbnfNode::Choice(choices) => pending.extend(choices.into_iter().rev()),
        GbnfNode::Rule(rule)
          if matches!(self.rules[rule].1, GbnfNode::Choice(_))
            && !self.expanded.contains(&rule) =>
        {
          self.expanded.insert(rule);
          pending.push(self.rules[rule].1.clone());
        }
        GbnfNode::Sequence(elements) if elements.len() == 1 => {
          pending.extend(elements);
        }
        node => others.push(node),
      }
    }

    (singles, others)
  }

  fn pending(&self, mask: u64) -> Option<&(u64, BTreeMap<usize, u64>)> {
    let markers = mask & self.markers();

    if markers == 0 {
      return None;
    }

    self
      .pendings
      .get(markers.trailing_zeros() as usize - self.atoms.len())
  }

  fn recursion(&mut self, node: &GbnfNode) -> usize {
    if let Some((_, rule)) =
      self.recursions.iter().find(|(other, _)| other == node)
    {
      return *rule;
    }

    let rule = self.rules.len();

    let summary = self.summary(node);

    self.rules.push((
      format!("s-{rule}"),
      GbnfNode::Choice(vec![
        GbnfNode::Empty,
        GbnfNode::Sequence(vec![node.clone(), GbnfNode::Rule(rule)]),
      ]),
    ));

    self.summaries.push(GbnfSummary {
      nullable: true,
      ..summary
    });

    self.recursions.push((node.clone(), rule));

    rule
  }

  fn reference(&mut self, rule: usize, first: u64, right: u64) -> GbnfParts {
    let summary = self.summaries[rule].clone();

    let pending = first & self.markers();

    let first = first & !self.markers();

    if summary.first & first == 0 {
      return GbnfParts::new(LarkExpression::Never, summary.nullable);
    }

    let first = if summary.first & !first == 0 {
      self.all()
    } else {
      first & summary.first
    };

    let conflicts = summary.conflicts();

    if let Some(class) = Self::bare(right)
      && !summary.last.contains(&class)
    {
      return GbnfParts::new(LarkExpression::Never, summary.nullable);
    }

    let right = if Self::bare(right).is_some() {
      right
    } else {
      right & conflicts
        | if right & !conflicts == 0 {
          0
        } else {
          Self::END
        }
    };

    let pending = match self.pending(pending) {
      Some((indirect, _)) if summary.first & indirect != 0 => pending,
      _ => 0,
    };

    let first = first | pending;

    self.requested.insert((rule, first, right));

    GbnfParts::new(
      LarkExpression::Text(self.version(rule, first, right)),
      summary.nullable,
    )
  }

  fn repetition(
    &mut self,
    node: &GbnfNode,
    operator: &str,
    first: u64,
    right: u64,
  ) -> GbnfParts {
    if operator == "?" {
      let parts = self.compile(node, first, right);
      return GbnfParts::new(parts.expression, true);
    }

    let summary = self.summary(node);

    let context = summary.first | right;

    if summary.nullable
      || Self::bare(right).is_some()
      || summary.blocks(context).len() > 1
    {
      let rule = self.recursion(node);

      return if operator == "+" {
        self.sequence(&[node.clone(), GbnfNode::Rule(rule)], first, right)
      } else {
        self.reference(rule, first, right)
      };
    }

    let all = self.all();

    let body = self.compile(node, all, context).expression;

    if summary.first & !first == 0 && first & self.markers() == 0 {
      return GbnfParts {
        empty: operator == "*",
        expression: body.clone().repeat("+"),
        plus: Some(body),
      };
    }

    let head = self.compile(node, first, context).expression;

    GbnfParts::new(
      LarkExpression::sequence(vec![head, body.repeat("*")]),
      operator == "*",
    )
  }

  fn representatives(
    versions: &[(usize, String, String)],
  ) -> HashMap<String, String> {
    let mut classes = versions
      .iter()
      .map(|(rule, name, _)| (name.clone(), rule.to_string()))
      .collect::<HashMap<String, String>>();

    let mut count = 0;

    loop {
      let mut signatures = HashMap::<(usize, String), String>::new();

      let mut next = HashMap::new();

      for (rule, name, body) in versions {
        let signature = (*rule, GbnfGrammar::rename(body, &classes));

        let representative =
          signatures.entry(signature).or_insert_with(|| name.clone());

        next.insert(name.clone(), representative.clone());
      }

      if signatures.len() == count {
        break;
      }

      count = signatures.len();

      classes = next;
    }

    let mut representatives = HashMap::<String, String>::new();

    for (_, name, _) in versions {
      let class = &classes[name];

      let shortest = versions
        .iter()
        .map(|(_, other, _)| other)
        .filter(|other| classes[*other] == *class)
        .min_by_key(|other| (other.len(), other.as_str()))
        .unwrap_or(name);

      representatives.insert(name.clone(), shortest.clone());
    }

    representatives
  }

  fn restrict(&mut self, terminal: usize, first: u64) -> LarkExpression {
    let GbnfTerminal {
      first: leading,
      hir,
      keywords,
      text,
      ..
    } = &self.terminals[terminal];

    if leading & !first == 0 {
      return LarkExpression::Text(text.clone());
    }

    if leading & first == 0 {
      return LarkExpression::Never;
    }

    let Some(hir) = hir else {
      return LarkExpression::Never;
    };

    let begun = Self::begin(hir, &self.class(first));

    let keywords = keywords.iter().map(String::as_str).collect::<Vec<&str>>();

    match GbnfGrammar::subtract(&begun, &keywords) {
      Ok(Some(pattern)) => {
        let name = format!("t{first:x}{}", &text[1..]);
        self.restricted.insert(name.clone(), pattern);
        LarkExpression::Text(name)
      }
      Ok(None) => LarkExpression::Never,
      Err(_) => LarkExpression::Text(text.clone()),
    }
  }

  pub(crate) fn rules(&mut self) -> Vec<(String, String)> {
    self.analyze();

    let all = self.all();

    let root = match self.entry {
      Some(entry) => self.reference(entry, all, Self::END).optional(),
      None => LarkExpression::Empty,
    };

    let closing = self
      .closing
      .iter()
      .map(|text| LarkExpression::Text(text.clone()))
      .chain(iter::once(LarkExpression::Empty))
      .collect::<Vec<LarkExpression>>();

    let mut rules = vec![(
      "root".to_string(),
      GbnfGrammar::alternatives(vec![LarkExpression::sequence(vec![
        self.ws(),
        root,
        LarkExpression::choice(&closing),
      ])]),
    )];

    let mut emitted = BTreeMap::new();

    while let Some(key) = self
      .requested
      .iter()
      .find(|key| !emitted.contains_key(*key))
      .copied()
    {
      let (rule, first, right) = key;

      let node = self.rules[rule].1.clone();

      let alternatives = self.alternatives(&node, first, right);

      emitted.insert(key, alternatives);
    }

    let versions = emitted
      .into_iter()
      .map(|((rule, first, right), alternatives)| {
        (
          rule,
          self.version(rule, first, right),
          GbnfGrammar::alternatives(alternatives),
        )
      })
      .collect::<Vec<(usize, String, String)>>();

    let representatives = Self::representatives(&versions);

    for (_, name, body) in &versions {
      if representatives[name] == *name {
        rules.push((name.clone(), GbnfGrammar::rename(body, &representatives)));
      }
    }

    rules[0].1 = GbnfGrammar::rename(&rules[0].1, &representatives);

    rules
  }

  fn separator(&mut self) -> LarkExpression {
    if self.trivia.is_empty() {
      LarkExpression::Never
    } else {
      self.separated = true;
      LarkExpression::Text("sep".into())
    }
  }

  fn sequence(
    &mut self,
    elements: &[GbnfNode],
    first: u64,
    right: u64,
  ) -> GbnfParts {
    let Some((head, rest)) = elements.split_first() else {
      return GbnfParts::new(LarkExpression::Never, true);
    };

    if rest.is_empty() {
      return self.compile(head, first, right);
    }

    let suffix = self.summary(&GbnfNode::Sequence(rest.to_vec()));

    let bare = Self::bare(right).is_some();

    let context =
      suffix.first | if suffix.nullable && !bare { right } else { 0 };

    if let GbnfNode::Immediate(terminal) | GbnfNode::Terminal(terminal) = head {
      return self.terminal(*terminal, rest, first, right, context);
    }

    if let GbnfNode::Sequence(inner) = head
      && self.deferred(&self.summary(head), context)
    {
      let elements =
        inner.iter().chain(rest).cloned().collect::<Vec<GbnfNode>>();
      return self.sequence(&elements, first, right);
    }

    let mut alternatives = Vec::new();

    let expanded = self.expanded.clone();

    let (singles, others) = if self.summary(head).blocks(context).len() > 1
      || bare && suffix.nullable
      || self.deferred(&self.summary(head), context)
    {
      self.partition(head, context)
    } else {
      (BTreeMap::new(), vec![head.clone()])
    };

    for (class, nodes) in singles {
      let texts = nodes
        .iter()
        .map(|node| self.compile(node, first, Self::BARE | class).expression)
        .collect::<Vec<LarkExpression>>();

      let text = Self::merge(texts);

      if text == LarkExpression::Never {
        continue;
      }

      alternatives.push(self.boundary(text, class, rest, right, context));
    }

    if others.is_empty() {
      self.expanded = expanded;
      return GbnfParts::new(Self::merge(alternatives), false);
    }

    let head = &if others.len() == 1 {
      others[0].clone()
    } else {
      GbnfNode::Choice(others)
    };

    let summary = self.summary(head);

    let all = self.all();

    let blocks = summary.blocks(context);

    if bare && suffix.nullable {
      alternatives.push(self.compile(head, first, right).expression);
    }

    if blocks.len() <= 1 {
      let head = self.compile(head, first, context).expression;
      let parts = self.sequence(rest, all, right);
      let rest = if bare {
        parts.expression
      } else {
        parts.optional()
      };
      alternatives.push(LarkExpression::sequence(vec![head, rest]));
    } else {
      for block in blocks {
        let head = self.compile(head, first, block).expression;

        let parts = self.sequence(rest, block, right);

        let rest =
          GbnfParts::new(parts.expression, parts.empty && right & !block == 0)
            .optional();

        alternatives.push(LarkExpression::sequence(vec![head, rest]));
      }
    }

    self.expanded = expanded;

    let empty = if summary.nullable {
      let parts = self.sequence(rest, first, right);
      alternatives.push(parts.expression);
      parts.empty
    } else {
      false
    };

    GbnfParts::new(Self::merge(alternatives), empty)
  }

  fn split(
    &self,
    conflicts: u64,
    rest: &[GbnfNode],
    context: u64,
  ) -> (u64, u64) {
    let Some((indirect, _)) =
      self.pending(conflicts).filter(|_| !rest.is_empty())
    else {
      return (conflicts & self.all(), 0);
    };

    let direct = conflicts & self.all() & !indirect;

    let pending = if context & indirect == 0 {
      0
    } else {
      conflicts & self.markers()
    };

    (direct, pending)
  }

  fn starts(
    node: &GbnfNode,
    rules: &[(BTreeSet<usize>, bool)],
  ) -> (BTreeSet<usize>, bool) {
    match node {
      GbnfNode::Choice(choices) => {
        let mut starts = BTreeSet::new();

        let mut nullable = false;

        for choice in choices {
          let (choice, empty) = Self::starts(choice, rules);
          starts.extend(choice);
          nullable |= empty;
        }

        (starts, nullable)
      }
      GbnfNode::Empty => (BTreeSet::new(), true),
      GbnfNode::Never => (BTreeSet::new(), false),
      GbnfNode::Repetition { node, operator } => {
        let (starts, nullable) = Self::starts(node, rules);
        (starts, nullable || *operator != "+")
      }
      GbnfNode::Rule(rule) => rules[*rule].clone(),
      GbnfNode::Sequence(elements) => {
        let mut starts = BTreeSet::new();

        for element in elements {
          let (element, nullable) = Self::starts(element, rules);

          starts.extend(element);

          if !nullable {
            return (starts, false);
          }
        }

        (starts, true)
      }
      GbnfNode::Immediate(terminal) | GbnfNode::Terminal(terminal) => {
        (BTreeSet::from([*terminal]), false)
      }
    }
  }

  fn successor(
    node: &GbnfNode,
    after: &BTreeSet<usize>,
    starts: &[(BTreeSet<usize>, bool)],
    rules: &mut [BTreeSet<usize>],
    terminals: &mut [BTreeSet<usize>],
  ) {
    match node {
      GbnfNode::Choice(choices) => {
        for choice in choices {
          Self::successor(choice, after, starts, rules, terminals);
        }
      }
      GbnfNode::Empty | GbnfNode::Never => {}
      GbnfNode::Repetition { node, operator } => {
        let mut after = after.clone();

        if *operator != "?" {
          after.extend(Self::starts(node, starts).0);
        }

        Self::successor(node, &after, starts, rules, terminals);
      }
      GbnfNode::Rule(rule) => rules[*rule].extend(after),
      GbnfNode::Sequence(elements) => {
        let mut after = after.clone();

        for element in elements.iter().rev() {
          Self::successor(element, &after, starts, rules, terminals);

          let (element, nullable) = Self::starts(element, starts);

          if !nullable {
            after.clear();
          }

          after.extend(element);
        }
      }
      GbnfNode::Immediate(terminal) | GbnfNode::Terminal(terminal) => {
        terminals[*terminal].extend(after);
      }
    }
  }

  fn successors(&self) -> Vec<BTreeSet<usize>> {
    let mut starts = vec![(BTreeSet::new(), false); self.rules.len()];

    loop {
      let next = self
        .rules
        .iter()
        .map(|(_, node)| Self::starts(node, &starts))
        .collect::<Vec<(BTreeSet<usize>, bool)>>();

      if next == starts {
        break;
      }

      starts = next;
    }

    let mut rules = vec![BTreeSet::new(); self.rules.len()];

    let mut terminals = vec![BTreeSet::new(); self.terminals.len()];

    loop {
      let before = rules.clone();

      for (rule, (_, node)) in self.rules.iter().enumerate() {
        let after = rules[rule].clone();
        Self::successor(node, &after, &starts, &mut rules, &mut terminals);
      }

      if rules == before {
        break;
      }
    }

    terminals
  }

  fn summary(&self, node: &GbnfNode) -> GbnfSummary {
    match node {
      GbnfNode::Choice(choices) => {
        let mut summary = GbnfSummary::default();

        for choice in choices {
          let choice = self.summary(choice);
          summary.first |= choice.first;
          summary.last.extend(choice.last);
          summary.nullable |= choice.nullable;
        }

        summary
      }
      GbnfNode::Empty => GbnfSummary {
        nullable: true,
        ..GbnfSummary::default()
      },
      GbnfNode::Never => GbnfSummary::default(),
      GbnfNode::Repetition { node, operator } => {
        let summary = self.summary(node);

        GbnfSummary {
          nullable: summary.nullable || *operator != "+",
          ..summary
        }
      }
      GbnfNode::Rule(rule) => self.summaries[*rule].clone(),
      GbnfNode::Sequence(elements) => {
        let mut summary = GbnfSummary {
          nullable: true,
          ..GbnfSummary::default()
        };

        for element in elements {
          let element = self.summary(element);

          if summary.nullable {
            summary.first |= element.first;
          }

          if element.nullable {
            summary.last.extend(element.last);
          } else {
            summary.last = element.last;
          }

          summary.nullable &= element.nullable;
        }

        summary
      }
      GbnfNode::Immediate(terminal) | GbnfNode::Terminal(terminal) => {
        let terminal = &self.terminals[*terminal];

        let last = if terminal.variants.is_empty() {
          BTreeSet::from([terminal.conflicts])
        } else {
          terminal
            .variants
            .iter()
            .map(|(conflicts, _)| *conflicts)
            .collect()
        };

        GbnfSummary {
          first: terminal.first,
          last,
          nullable: false,
        }
      }
    }
  }

  fn terminal(
    &mut self,
    terminal: usize,
    rest: &[GbnfNode],
    first: u64,
    right: u64,
    context: u64,
  ) -> GbnfParts {
    let augment = self
      .pending(first)
      .and_then(|(_, second)| second.get(&terminal))
      .copied()
      .unwrap_or_default();

    let first = first & !self.markers();

    let variants = if self.terminals[terminal].variants.is_empty() {
      vec![(
        self.restrict(terminal, first),
        self.terminals[terminal].conflicts,
      )]
    } else {
      (0..self.terminals[terminal].variants.len())
        .map(|variant| {
          (
            self.variant(terminal, variant, first),
            self.terminals[terminal].variants[variant].0,
          )
        })
        .collect()
    };

    let mut alternatives = Vec::new();

    for (text, conflicts) in variants {
      if text == LarkExpression::Never {
        continue;
      }

      let conflicts = if augment == 0 {
        conflicts
      } else {
        conflicts & self.all() | augment
      };

      alternatives.push(self.boundary(text, conflicts, rest, right, context));
    }

    GbnfParts::new(Self::merge(alternatives), false)
  }

  fn terminal_node(&self, text: &str) -> GbnfNode {
    self
      .terminals
      .iter()
      .position(|terminal| terminal.text == text)
      .map_or(GbnfNode::Never, GbnfNode::Terminal)
  }

  fn transitions(
    dfa: &GbnfDfa,
    live: &[bool],
    state: usize,
    class: Option<&hir::ClassUnicode>,
  ) -> Vec<(hir::ClassUnicode, usize)> {
    let mut targets = BTreeMap::<usize, Vec<hir::ClassUnicodeRange>>::new();

    for byte in 0..0x80 {
      let Some(next) = dfa.edges[state][usize::from(byte)] else {
        continue;
      };

      let character = char::from(byte);

      let allowed = class.is_none_or(|class| {
        class
          .ranges()
          .iter()
          .any(|range| range.start() <= character && character <= range.end())
      });

      if live[next] && allowed {
        targets
          .entry(next)
          .or_default()
          .push(hir::ClassUnicodeRange::new(character, character));
      }
    }

    targets
      .into_iter()
      .map(|(next, ranges)| (hir::ClassUnicode::new(ranges), next))
      .collect()
  }

  fn variant(
    &mut self,
    terminal: usize,
    variant: usize,
    first: u64,
  ) -> LarkExpression {
    let GbnfTerminal {
      first: leading,
      text,
      variants,
      ..
    } = &self.terminals[terminal];

    let Some(dfa) = &self.dfa else {
      return LarkExpression::Never;
    };

    if leading & first == 0 {
      return LarkExpression::Never;
    }

    let first = if leading & !first == 0 { 0 } else { first };

    let class = (first != 0).then(|| self.class(first));

    let suffix = &text[1..];

    let ends = &variants[variant].1;

    let live = dfa.live(ends);

    let state = |state: usize| format!("w{variant}-{state}{suffix}");

    let mut rules = Vec::new();

    let start = Self::transitions(dfa, &live, 0, class.as_ref());

    if start.is_empty() {
      return LarkExpression::Never;
    }

    let mut pending =
      start.iter().map(|(_, next)| *next).collect::<Vec<usize>>();

    let mut seen = pending.iter().copied().collect::<HashSet<usize>>();

    let name = format!("v{variant}-{first:x}{suffix}");

    rules.push((
      name.clone(),
      start
        .iter()
        .map(|(class, next)| {
          format!("{} {}", GbnfGrammar::class(class), state(*next))
        })
        .collect::<Vec<String>>()
        .join(" | "),
    ));

    while let Some(current) = pending.pop() {
      let transitions = Self::transitions(dfa, &live, current, None);

      let mut alternatives = Vec::new();

      if ends.contains(&current) {
        alternatives.push("\"\"".to_string());
      }

      for (class, next) in transitions {
        alternatives.push(format!(
          "{} {}",
          GbnfGrammar::class(&class),
          state(next)
        ));

        if seen.insert(next) {
          pending.push(next);
        }
      }

      rules.push((state(current), alternatives.join(" | ")));
    }

    self.restricted.extend(rules);

    LarkExpression::Text(name)
  }

  fn version(&self, rule: usize, first: u64, right: u64) -> String {
    let name = &self.rules[rule].0;

    let first = if first & self.all() == self.all() {
      first & !self.all()
    } else {
      first
    };

    if (first, right) == (0, Self::END) {
      return name.clone();
    }

    let (prefix, rest) = name.split_once('-').unwrap_or((name, ""));

    if let Some(class) = Self::bare(right) {
      return format!("{prefix}{first:x}-b{class:x}-{rest}");
    }

    format!("{prefix}{first:x}-{right:x}-{rest}")
  }

  fn ws(&self) -> LarkExpression {
    if self.trivia.is_empty() {
      LarkExpression::Empty
    } else {
      LarkExpression::Text("ws".into())
    }
  }
}
