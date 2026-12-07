use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Accessor<'src> {
  pub(crate) child: Child<'src>,
  pub(crate) index: usize,
  pub(crate) many: bool,
  pub(crate) name: String,
}

impl Display for Accessor<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    const KEYWORDS: &[&str] = &[
      "abstract", "as", "async", "await", "become", "box", "break", "const",
      "continue", "do", "dyn", "else", "enum", "extern", "false", "final",
      "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro", "match",
      "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
      "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe",
      "unsized", "use", "virtual", "where", "while", "yield",
    ];

    let name = &self.name;

    let prefix = if KEYWORDS.contains(&name.as_str()) {
      "r#"
    } else {
      ""
    };

    let item = match &self.child {
      Child::Node(node) => (*node).to_string(),
      Child::Tokens(_) => "::langue::SyntaxToken".into(),
    };

    writeln!(f)?;

    if self.many {
      writeln!(
        f,
        "  pub fn {prefix}{name}(&self) -> impl Iterator<Item = {item}> {{"
      )?;
    } else {
      writeln!(f, "  #[must_use]")?;
      writeln!(f, "  pub fn {prefix}{name}(&self) -> Option<{item}> {{")?;
    }

    match &self.child {
      Child::Node(node) => {
        write!(f, "    self.0.children()")?;

        match (self.many, self.index) {
          (false, 0) => write!(f, ".find_map({node}::cast)")?,
          (false, index) => {
            write!(f, ".filter_map({node}::cast).nth({index})")?;
          }
          (true, 0) => write!(f, ".filter_map({node}::cast)")?,
          (true, index) => {
            write!(f, ".filter_map({node}::cast).skip({index})")?;
          }
        }
      }
      Child::Tokens(kinds) => {
        writeln!(f, "    self")?;
        writeln!(f, "      .0")?;
        writeln!(f, "      .children_with_tokens()")?;
        writeln!(f, "      .filter_map(::langue::SyntaxElement::into_token)")?;

        let mut runs = Vec::<(u16, u16)>::new();

        for kind in kinds {
          match runs.last_mut() {
            Some((_, end)) if *end + 1 == kind.0 => *end = kind.0,
            _ => runs.push((kind.0, kind.0)),
          }
        }

        let pattern = runs
          .iter()
          .map(|(start, end)| {
            if start == end {
              start.to_string()
            } else {
              format!("{start}..={end}")
            }
          })
          .collect::<Vec<String>>()
          .join(" | ");

        let predicate = format!(
          "|token| matches!(token.kind(), ::langue::SyntaxKind({pattern}))"
        );

        match (self.many, self.index) {
          (false, 0) => write!(f, "      .find({predicate})")?,
          (false, index) => {
            write!(f, "      .filter({predicate})\n      .nth({index})")?;
          }
          (true, 0) => write!(f, "      .filter({predicate})")?,
          (true, index) => {
            write!(f, "      .filter({predicate})\n      .skip({index})")?;
          }
        }
      }
    }

    writeln!(f)?;
    writeln!(f, "  }}")
  }
}
