use super::*;

static LANGUE: LazyLock<Language> = LazyLock::new(|| {
  include_str!("../examples/langue.langue")
    .parse::<Language>()
    .unwrap()
});

struct Block<'a> {
  content: Range<usize>,
  end: usize,
  file: Option<&'a str>,
  formatted: bool,
  info: &'a str,
  line: usize,
  section: usize,
}

impl Block<'_> {
  fn expectation(&self) -> Option<Section> {
    if self.formatted {
      return Some(Section::Format);
    }

    self.info.parse::<Section>().ok()
  }

  fn name(&self) -> String {
    if self.formatted {
      format!("{} formatted", self.info)
    } else {
      self.info.into()
    }
  }
}

struct Compiled {
  diagnostics: Vec<Diagnostic>,
  language: Option<Language>,
  name: Option<String>,
}

impl Compiled {
  fn new(source: &str) -> Self {
    let (diagnostics, language) = check_and_compile(source);

    Self {
      diagnostics,
      language,
      name: Parser::parse(source)
        .ok()
        .map(|grammar| grammar.name.text.to_owned()),
    }
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Input {
  pub case: Case,
  pub file: Option<String>,
  pub grammar: Option<usize>,
  pub(crate) section: usize,
  pub snapshot: bool,
  pub tag: String,
}

#[derive(Clone, Copy)]
enum Owner {
  Grammar(usize),
  Input(usize),
}

struct Group<'a, 'b> {
  inputs: Vec<&'a Input>,
  language: &'b Language,
}

struct Heading {
  grammar: Option<usize>,
  level: usize,
  name: String,
  parent: Option<usize>,
  snapshot: bool,
}

enum State<'a> {
  Fence {
    fence: &'a str,
    file: Option<&'a str>,
    formatted: bool,
    info: &'a str,
    line: usize,
    opening: Range<usize>,
  },
  Prose,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Markdown {
  pub grammar: Option<String>,
  pub grammars: Vec<Case>,
  pub inputs: Vec<Input>,
  text: String,
}

impl Markdown {
  #[must_use]
  pub fn bless(&self, default: Option<&str>) -> String {
    self.bless_with(default, &())
  }

  #[must_use]
  pub fn bless_with(
    &self,
    default: Option<&str>,
    hooks: &impl Hooks,
  ) -> String {
    let compiled = self.compile();

    let default = default.map(Compiled::new);

    let mut blessed = Vec::new();

    for (case, grammar) in self.grammars.iter().zip(&compiled) {
      blessed.push((case, case.bless_check(&LANGUE, &grammar.diagnostics)));
    }

    let (groups, _) = self.groups(&compiled, default.as_ref());

    for Group { inputs, language } in groups {
      if inputs[0].file.is_none() {
        for input in inputs {
          blessed.push((&input.case, input.case.bless(language, hooks)));
        }
        continue;
      }

      let cases = Self::cases(&inputs);

      for ((_, case), outcome) in
        cases.iter().zip(Case::files(language, hooks, &cases))
      {
        blessed.push((
          case,
          case.blessed(language, &outcome.parse, &outcome.unclaimed),
        ));
      }
    }

    let mut edits = blessed
      .into_iter()
      .flat_map(|(case, (mut edits, missing))| {
        if let Some(diagnostics) = missing {
          edits.push((
            case.end..case.end,
            format!("\n```diagnostics\n{diagnostics}```\n"),
          ));
        }

        edits
      })
      .collect::<Vec<(Range<usize>, String)>>();

    edits.sort_by_key(|(range, _)| range.start);

    let mut text = self.text.clone();

    for (range, replacement) in edits.into_iter().rev() {
      if range.start == self.text.len() && !self.text.ends_with('\n') {
        text.replace_range(range, &format!("\n{replacement}"));
      } else {
        text.replace_range(range, &replacement);
      }
    }

    text
  }

  fn cases<'a>(inputs: &[&'a Input]) -> Vec<(&'a str, &'a Case)> {
    inputs
      .iter()
      .map(|input| (input.file.as_deref().unwrap_or_default(), &input.case))
      .collect()
  }

  fn closes(line: &str, fence: &str) -> bool {
    let trimmed = line.trim();

    let character = fence.chars().next().unwrap_or_default();

    trimmed.len() >= fence.len() && trimmed.chars().all(|c| c == character)
  }

  fn compile(&self) -> Vec<Compiled> {
    self
      .grammars
      .iter()
      .map(|case| Compiled::new(&case.source))
      .collect()
  }

  #[must_use]
  pub fn default_cases(&self, default: &str) -> Vec<&Case> {
    let name = Parser::parse(default).ok().map(|grammar| grammar.name.text);

    self
      .inputs
      .iter()
      .filter(|input| {
        input.grammar.is_none() && name == Some(input.tag.as_str())
      })
      .map(|input| &input.case)
      .collect()
  }

  fn fence(line: &str) -> Option<(&str, &str, Option<&str>, bool)> {
    let trimmed = line.trim_start_matches(' ');

    if line.len() - trimmed.len() > 3 {
      return None;
    }

    let character =
      trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;

    let rest = trimmed.trim_start_matches(character);

    let fence = &trimmed[..trimmed.len() - rest.len()];

    if fence.len() < 3 || (character == '`' && rest.contains('`')) {
      return None;
    }

    let mut words = rest.split_whitespace();

    let info = words.next().unwrap_or_default();

    let (file, formatted) = match words.next() {
      Some("formatted") => (None, true),
      file => (file, false),
    };

    Some((fence, info, file, formatted))
  }

  fn front_matter(
    text: &str,
    diagnostics: &mut Vec<Diagnostic>,
  ) -> (Option<String>, usize) {
    let Some(rest) = text.strip_prefix("---\n") else {
      return (None, 0);
    };

    let Some(end) = rest.find("\n---\n") else {
      diagnostics.push(Diagnostic::new("unclosed front matter", 0..3));
      return (None, 0);
    };

    let mut grammar = None;

    let mut offset = 4;

    for line in rest[..=end].split_inclusive('\n') {
      let range = offset..offset + line.trim_end().len();

      offset += line.len();

      match line.split_once(':') {
        Some(("grammar", path)) => grammar = Some(path.trim().to_owned()),
        Some((key, _)) => diagnostics.push(Diagnostic::new(
          format!(
            "unknown front matter key `{}`, expected `grammar`",
            key.trim()
          ),
          range,
        )),
        None if line.trim().is_empty() => {}
        None => {
          diagnostics
            .push(Diagnostic::new("expected `grammar: <path>`", range));
        }
      }
    }

    (grammar, end + 9)
  }

  fn groups<'a, 'b>(
    &'a self,
    compiled: &'b [Compiled],
    default: Option<&'b Compiled>,
  ) -> (Vec<Group<'a, 'b>>, Vec<(&'a Case, Failure)>) {
    let mut groups = Vec::<Group>::new();

    let mut sections = HashMap::<usize, usize>::new();

    let mut failures = Vec::new();

    for input in &self.inputs {
      let language = match Self::language(input, compiled, default) {
        Ok(Some(language)) => language,
        Ok(None) => continue,
        Err(failure) => {
          failures.push((&input.case, failure));
          continue;
        }
      };

      if input.file.is_some() {
        if let Some(group) = sections.get(&input.section) {
          groups[*group].inputs.push(input);
          continue;
        }

        sections.insert(input.section, groups.len());
      }

      groups.push(Group {
        inputs: vec![input],
        language,
      });
    }

    (groups, failures)
  }

  fn heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start_matches(' ');

    if line.len() - trimmed.len() > 3 {
      return None;
    }

    let title = trimmed.trim_start_matches('#');

    let level = trimmed.len() - title.len();

    if !(1..=6).contains(&level)
      || !(title.is_empty() || title.starts_with([' ', '\t']))
    {
      return None;
    }

    Some((level, title.trim().trim_end_matches('#').trim_end()))
  }

  fn language<'a>(
    input: &Input,
    compiled: &'a [Compiled],
    default: Option<&'a Compiled>,
  ) -> Result<Option<&'a Language>, Failure> {
    let grammar = match input.grammar {
      Some(grammar) => Some(&compiled[grammar]),
      None => default,
    };

    let expectations = !input.case.spans.is_empty();

    let Some(grammar) = grammar else {
      return if expectations {
        Err(Failure::Grammar {
          message: "no grammar for input".into(),
        })
      } else {
        Ok(None)
      };
    };

    if grammar.name.as_deref() != Some(input.tag.as_str()) {
      return if expectations {
        Err(Failure::Grammar {
          message: format!(
            "`{}` block does not match grammar `{}`",
            input.tag,
            grammar.name.as_deref().unwrap_or_default(),
          ),
        })
      } else {
        Ok(None)
      };
    }

    match &grammar.language {
      Some(language) => Ok(Some(language)),
      None => Err(Failure::Grammar {
        message: "grammar has errors".into(),
      }),
    }
  }

  #[must_use]
  pub fn run(&self, default: Option<&str>) -> Vec<(&Case, Vec<Failure>)> {
    self.run_with(default, &())
  }

  #[must_use]
  pub fn run_with(
    &self,
    default: Option<&str>,
    hooks: &impl Hooks,
  ) -> Vec<(&Case, Vec<Failure>)> {
    let compiled = self.compile();

    let default = default.map(Compiled::new);

    let mut results = Vec::new();

    for (case, grammar) in self.grammars.iter().zip(&compiled) {
      results.push((case, case.check(&LANGUE, &grammar.diagnostics)));
    }

    let (groups, failures) = self.groups(&compiled, default.as_ref());

    let mut inputs = failures
      .into_iter()
      .map(|(case, failure)| (case, vec![failure]))
      .collect::<Vec<(&Case, Vec<Failure>)>>();

    for group in groups {
      if group.inputs[0].file.is_none() {
        for input in group.inputs {
          inputs
            .push((&input.case, input.case.run_with(group.language, hooks)));
        }
        continue;
      }

      let cases = Self::cases(&group.inputs);

      inputs.extend(cases.iter().map(|(_, case)| *case).zip(Case::run_files(
        group.language,
        hooks,
        &cases,
      )));
    }

    inputs.sort_by_key(|(case, _)| case.end);

    results.extend(inputs);

    results
  }

  fn scan<'a>(
    text: &'a str,
    start: usize,
    diagnostics: &mut Vec<Diagnostic>,
  ) -> (Vec<Heading>, Vec<Block<'a>>) {
    let mut headings = vec![Heading {
      grammar: None,
      level: 0,
      name: String::new(),
      parent: None,
      snapshot: false,
    }];

    let mut current = 0;

    let mut blocks = Vec::new();

    let mut state = State::Prose;

    let mut offset = start;

    let first = text[..start].matches('\n').count() + 1;

    for (number, raw) in (first..).zip(text[start..].split_inclusive('\n')) {
      let range = offset..offset + raw.len();

      offset += raw.len();

      let line = raw.trim_end_matches(['\n', '\r']);

      match state {
        State::Fence {
          fence,
          file,
          formatted,
          info,
          line: open,
          ref opening,
        } => {
          if Self::closes(line, fence) {
            blocks.push(Block {
              content: opening.end..range.start,
              end: range.end,
              file,
              formatted,
              info,
              line: open,
              section: current,
            });

            state = State::Prose;
          }
        }
        State::Prose => {
          if let Some((fence, info, file, formatted)) = Self::fence(line) {
            state = State::Fence {
              fence,
              file,
              formatted,
              info,
              line: number,
              opening: range,
            };
          } else if let Some((level, title)) = Self::heading(line) {
            let mut parent = current;

            while headings[parent].level >= level {
              parent = headings[parent].parent.unwrap_or_default();
            }

            let name = if headings[parent].name.is_empty() {
              title.to_owned()
            } else {
              format!("{} - {title}", headings[parent].name)
            };

            headings.push(Heading {
              grammar: None,
              level,
              name,
              parent: Some(parent),
              snapshot: false,
            });

            current = headings.len() - 1;
          } else if line.trim() == "<!-- snapshot -->" {
            headings[current].snapshot = true;
          }
        }
      }
    }

    if let State::Fence { opening, .. } = state {
      diagnostics.push(Diagnostic::new(
        "unclosed code block",
        opening.start..opening.start + text[opening.clone()].trim_end().len(),
      ));
    }

    (headings, blocks)
  }

  #[must_use]
  pub fn snapshots(&self, default: Option<&str>) -> Vec<(&Case, String)> {
    let compiled = self.compile();

    let default = default.map(Compiled::new);

    let (groups, _) = self.groups(&compiled, default.as_ref());

    let mut snapshots = Vec::new();

    for Group { inputs, language } in groups {
      if !inputs.iter().any(|input| input.snapshot) {
        continue;
      }

      let actual = if inputs[0].file.is_none() {
        inputs
          .iter()
          .map(|input| input.case.snapshot(language))
          .collect()
      } else {
        Case::snapshot_files(language, &Self::cases(&inputs))
      };

      snapshots.extend(
        inputs
          .into_iter()
          .zip(actual)
          .filter(|(input, _)| input.snapshot)
          .map(|(input, snapshot)| (&input.case, snapshot)),
      );
    }

    snapshots
  }
}

impl FromStr for Markdown {
  type Err = Vec<Diagnostic>;

  fn from_str(text: &str) -> Result<Self, Self::Err> {
    let mut diagnostics = Vec::new();

    let (grammar, start) = Self::front_matter(text, &mut diagnostics);

    let (mut headings, blocks) = Self::scan(text, start, &mut diagnostics);

    let mut counts = vec![0_usize; headings.len()];

    for block in &blocks {
      if !block.info.is_empty() && block.expectation().is_none() {
        counts[block.section] += 1;
      }
    }

    let mut grammars = Vec::new();

    let mut inputs = Vec::<Input>::new();

    let mut last = None;

    let mut files = HashSet::new();

    for block in &blocks {
      if block.file.is_some()
        && (block.info == "langue" || block.expectation().is_some())
      {
        diagnostics.push(Diagnostic::new(
          format!("`{}` block cannot have a file name", block.info),
          block.content.clone(),
        ));
        continue;
      }

      let name =
        match (headings[block.section].name.as_str(), counts[block.section]) {
          ("", _) => format!("line {}", block.line),
          (name, 1) => name.to_owned(),
          (name, _) => format!("{name} (line {})", block.line),
        };

      let case = Case {
        diagnostics: None,
        end: block.end,
        format: None,
        name,
        source: text[block.content.clone()].into(),
        spans: Vec::new(),
        tree: None,
      };

      if let Some(section) = block.expectation() {
        let owner = match last {
          Some((Owner::Grammar(grammar), owner))
            if owner == block.section
              && section == Section::Diagnostics
              && !block.formatted =>
          {
            &mut grammars[grammar]
          }
          Some((Owner::Input(input), owner))
            if owner == block.section
              && (!block.formatted || inputs[input].tag == block.info) =>
          {
            &mut inputs[input].case
          }
          _ => {
            let message = if block.formatted {
              format!(
                "`{}` block must follow a `{}` block",
                block.name(),
                block.info,
              )
            } else {
              format!("`{}` block must follow an input block", block.info)
            };

            diagnostics.push(Diagnostic::new(message, block.content.clone()));
            continue;
          }
        };

        let slot = owner.section(section);

        if slot.is_some() {
          diagnostics.push(Diagnostic::new(
            format!("duplicate `{}` block", block.name()),
            block.content.clone(),
          ));
          continue;
        }

        *slot = Some(case.source);

        owner.spans.push((section, block.content.clone()));

        owner.end = block.end;

        continue;
      }

      match block.info {
        "" => {}
        "langue" => {
          headings[block.section].grammar = Some(grammars.len());

          last = Some((Owner::Grammar(grammars.len()), block.section));

          grammars.push(case);
        }
        tag => {
          if let Some(file) = block.file
            && !files.insert((block.section, file))
          {
            diagnostics.push(Diagnostic::new(
              format!("duplicate file `{file}`"),
              block.content.clone(),
            ));
            continue;
          }

          last = Some((Owner::Input(inputs.len()), block.section));

          inputs.push(Input {
            case,
            file: block.file.map(str::to_owned),
            grammar: iter::successors(Some(block.section), |section| {
              headings[*section].parent
            })
            .find_map(|section| headings[section].grammar),
            section: block.section,
            snapshot: headings[block.section].snapshot,
            tag: tag.into(),
          });
        }
      }
    }

    if !diagnostics.is_empty() {
      return Err(diagnostics);
    }

    Ok(Self {
      grammar,
      grammars,
      inputs,
      text: text.into(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  const EXPORTS: &str = r"grammar foo; kind bar: hoisted @export; token name = /[a-z]+/; trivia space = /\s+/; Items = (Def | Use)*; Def = 'def' name @def(bar); Use = 'use' name @ref(bar);";

  const GRAMMAR: &str = r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; trivia qux = /#[^\n]*/; Quux = bar*;";

  #[track_caller]
  fn case(name: &str, source: &str, end: usize) -> Case {
    Case {
      diagnostics: None,
      end,
      format: None,
      name: name.into(),
      source: source.into(),
      spans: Vec::new(),
      tree: None,
    }
  }

  #[test]
  fn bless() {
    let text = indoc! {"
      # foo

      ```foo
      a
      ```

      ```tree
      ```

      # bar

      ```foo
      A
      ```
    "};

    assert_eq!(
      text.parse::<Markdown>().unwrap().bless(Some(GRAMMAR)),
      indoc! {r#"
        # foo

        ```foo
        a
        ```

        ```tree
        ROOT@0..2
          Quux@0..1
            bar@0..1 "a"
          baz@1..2 "\n"
        ```

        # bar

        ```foo
        A
        ```

        ```diagnostics
        1:1: error: expected one of `bar`, end of file, found `A`
        ```
      "#},
    );
  }

  #[test]
  fn bless_files() {
    let text = indoc! {"
      ```foo a
      def b
      ```

      ```foo c
      use b
      ```
    "};

    assert_eq!(text.parse::<Markdown>().unwrap().bless(Some(EXPORTS)), text);
  }

  #[test]
  fn bless_with() {
    struct Foo;

    impl Hooks for Foo {
      fn validate(
        &self,
        _semantics: &Semantics,
        diagnostics: &mut Vec<Diagnostic>,
      ) {
        diagnostics.push(Diagnostic::warning("bar", 0..1));
      }
    }

    assert_eq!(
      indoc! {"
        ```foo
        a
        ```
      "}
      .parse::<Markdown>()
      .unwrap()
      .bless_with(Some(GRAMMAR), &Foo),
      indoc! {"
        ```foo
        a
        ```

        ```diagnostics
        1:1: warning: bar
        ```
      "},
    );
  }

  #[test]
  fn errors() {
    #[track_caller]
    fn case(text: &str, expected: &[Diagnostic]) {
      assert_eq!(text.parse::<Markdown>().unwrap_err(), expected);
    }

    case(
      "---\nfoo",
      &[Diagnostic::new("unclosed front matter", 0..3)],
    );
    case(
      "---\nfoo: bar\nbaz\n---\n",
      &[
        Diagnostic::new(
          "unknown front matter key `foo`, expected `grammar`",
          4..12,
        ),
        Diagnostic::new("expected `grammar: <path>`", 13..16),
      ],
    );
    case(
      "```foo\nbar\n",
      &[Diagnostic::new("unclosed code block", 0..6)],
    );
    case(
      "```tree\n```\n",
      &[Diagnostic::new(
        "`tree` block must follow an input block",
        8..8,
      )],
    );
    case(
      "```foo\n```\n# bar\n```tree\n```\n",
      &[Diagnostic::new(
        "`tree` block must follow an input block",
        25..25,
      )],
    );
    case(
      "```langue\n```\n```tree\n```\n",
      &[Diagnostic::new(
        "`tree` block must follow an input block",
        22..22,
      )],
    );
    case(
      "```foo\n```\n```tree\n```\n```tree\n```\n",
      &[Diagnostic::new("duplicate `tree` block", 31..31)],
    );
    case(
      "```foo\n```\n```bar formatted\n```\n",
      &[Diagnostic::new(
        "`bar formatted` block must follow a `bar` block",
        28..28,
      )],
    );
    case(
      "```foo\n```\n```foo formatted\n```\n```foo formatted\n```\n",
      &[Diagnostic::new("duplicate `foo formatted` block", 49..49)],
    );
    case(
      "```langue bar
```
",
      &[Diagnostic::new(
        "`langue` block cannot have a file name",
        14..14,
      )],
    );
    case(
      "```foo bar
```
```foo bar
```
",
      &[Diagnostic::new("duplicate file `bar`", 26..26)],
    );
  }

  #[test]
  fn parse() {
    let text = indoc! {"
      ---
      grammar: foo.langue
      ---
      ```langue
      grammar foo;
      ```

      # bar

      ````foo
      baz
      ````

      ```diagnostics
      qux
      ```

      ## quux

      <!-- snapshot -->

      ```sh
      corge
      ```

      ```foo
      grault
      ```

      # garply

      ```langue
      grammar waldo;
      ```

      ~~~waldo
      fred
      ~~~
    "};

    assert_eq!(
      text.parse::<Markdown>().unwrap(),
      Markdown {
        grammar: Some("foo.langue".into()),
        grammars: vec![
          case("line 4", "grammar foo;\n", 55),
          case("garply (line 32)", "grammar waldo;\n", 208),
        ],
        inputs: vec![
          Input {
            case: Case {
              diagnostics: Some("qux\n".into()),
              spans: vec![(Section::Diagnostics, 96..100)],
              ..case("bar", "baz\n", 104)
            },
            file: None,
            grammar: Some(0),
            section: 1,
            snapshot: false,
            tag: "foo".into(),
          },
          Input {
            case: case("bar - quux (line 22)", "corge\n", 149),
            file: None,
            grammar: Some(0),
            section: 2,
            snapshot: true,
            tag: "sh".into(),
          },
          Input {
            case: case("bar - quux (line 26)", "grault\n", 168),
            file: None,
            grammar: Some(0),
            section: 2,
            snapshot: true,
            tag: "foo".into(),
          },
          Input {
            case: case("garply (line 36)", "fred\n", 227),
            file: None,
            grammar: Some(1),
            section: 3,
            snapshot: false,
            tag: "waldo".into(),
          },
        ],
        text: text.into(),
      },
    );
  }

  #[test]
  fn run() {
    #[track_caller]
    fn case(
      text: &str,
      default: Option<&str>,
      expected: &[(&str, &[Failure])],
    ) {
      let markdown = text.parse::<Markdown>().unwrap();

      assert_eq!(
        markdown
          .run(default)
          .into_iter()
          .map(|(case, failures)| (case.name.as_str(), failures))
          .collect::<Vec<(&str, Vec<Failure>)>>(),
        expected
          .iter()
          .map(|(name, failures)| (*name, failures.to_vec()))
          .collect::<Vec<(&str, Vec<Failure>)>>(),
      );
    }

    case(
      indoc! {"
        # foo

        ```langue
        grammar foo;
        token bar = /a/;
        //    ^^^ label: first defined here
        token bar = /b/;
        //    ^^^ error[duplicate_definition]: duplicate definition of `bar`
        Baz = qux;
        //    ^^^ error[undefined_name]: undefined rule or token `qux`
        // help: define a rule, such as `qux = 'foo';`, or a token, such as `token qux = /foo/;`
        ```
      "},
      None,
      &[("foo", &[])],
    );

    case(
      indoc! {"
        ```langue
        grammar foo;
        Bar = 'baz';
        Qux = 'quux';
        // warning: unused rule `Bar`
        ```
      "},
      None,
      &[(
        "line 1",
        &[
          Failure::Diagnostics {
            actual: "3:1: warning: unused rule `Qux`\n".into(),
            expected: String::new(),
          },
          Failure::Marker {
            message: "no warning matches marker at 4:4".into(),
          },
        ],
      )],
    );

    case(
      indoc! {"
        # foo

        ```langue
        grammar foo;
        Bar = baz;
        //    ^^^ error
        ```

        ```foo
        ```

        # qux

        ```foo
        ```

        ```bar
        ```

        ```baz
        ```

        ```tree
        ```
      "},
      Some(GRAMMAR),
      &[
        ("foo (line 3)", &[]),
        (
          "foo (line 9)",
          &[Failure::Grammar {
            message: "grammar has errors".into(),
          }],
        ),
        ("qux (line 14)", &[]),
        (
          "qux (line 20)",
          &[Failure::Grammar {
            message: "`baz` block does not match grammar `foo`".into(),
          }],
        ),
      ],
    );

    case(
      indoc! {"
        ```langue
        grammar foo;
        Bar = baz;
        //    ^^^ error
        ```

        ```langue
        grammar bar;
        trivia space = /\\s+/;
        Baz = 'qux';
        ```

        ```bar
        qux
        ```
      "},
      None,
      &[("line 1", &[]), ("line 7", &[]), ("line 13", &[])],
    );

    case(
      indoc! {"
        ```foo
        a
        ```

        ```foo formatted
        b
        ```
      "},
      Some(GRAMMAR),
      &[(
        "line 1",
        &[Failure::Format {
          actual: "a\n".into(),
          expected: "b\n".into(),
        }],
      )],
    );

    case(
      "```foo\n```\n```tree\n```\n",
      None,
      &[(
        "line 1",
        &[Failure::Grammar {
          message: "no grammar for input".into(),
        }],
      )],
    );
  }

  #[test]
  fn run_with() {
    struct Foo;

    impl Hooks for Foo {
      fn validate(
        &self,
        _semantics: &Semantics,
        diagnostics: &mut Vec<Diagnostic>,
      ) {
        diagnostics.push(Diagnostic::warning("bar", 0..1));
      }
    }

    let markdown = indoc! {"
      ```foo
      a
      ```

      ```diagnostics
      1:1: warning: bar
      ```
    "}
    .parse::<Markdown>()
    .unwrap();

    assert_eq!(
      markdown
        .run_with(Some(GRAMMAR), &Foo)
        .into_iter()
        .map(|(case, failures)| (case.name.as_str(), failures))
        .collect::<Vec<(&str, Vec<Failure>)>>(),
      vec![("line 1", Vec::new())],
    );
  }

  #[test]
  fn snapshot_files() {
    let text = indoc! {"
      # foo

      <!-- snapshot -->

      ```foo a
      def b
      ```

      ```foo c
      use b
      ```
    "};

    let markdown = text.parse::<Markdown>().unwrap();

    assert_eq!(
      markdown
        .snapshots(Some(EXPORTS))
        .into_iter()
        .map(|(_, snapshot)| snapshot)
        .collect::<Vec<String>>(),
      [
        indoc! {r#"
          ROOT@0..6
            Items@0..5
              Def@0..5
                'def'@0..3 "def"
                space@3..4 " "
                name@4..5 "b" [def bar]
            space@5..6 "\n"
        "#},
        indoc! {r#"
          ROOT@0..6
            Items@0..5
              Use@0..5
                'use'@0..3 "use"
                space@3..4 " "
                name@4..5 "b" [ref bar]
            space@5..6 "\n"
        "#},
      ],
    );
  }

  #[test]
  fn snapshots() {
    let markdown = indoc! {"
      # foo

      <!-- snapshot -->

      ```foo
      A
      ```

      # bar

      ```foo
      a
      ```
    "}
    .parse::<Markdown>()
    .unwrap();

    assert_eq!(
      markdown
        .snapshots(Some(GRAMMAR))
        .into_iter()
        .map(|(case, snapshot)| (case.name.as_str(), snapshot))
        .collect::<Vec<(&str, String)>>(),
      [(
        "foo",
        indoc! {r#"
          ROOT@0..2
            Quux@0..1
              ERROR@0..1
                ERROR_TOKEN@0..1 "A"
            baz@1..2 "\n"
          error@0..1: expected one of `bar`, end of file, found `A`
          1:1: error: expected one of `bar`, end of file, found `A`
        "#}
        .into(),
      )],
    );
  }
}
