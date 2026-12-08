use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct RustAccessor<'src> {
  pub(crate) child: RustChild<'src>,
  pub(crate) index: usize,
  pub(crate) many: bool,
  pub(crate) name: String,
}

impl RustAccessor<'_> {
  pub(crate) fn merge(self, other: &Self) -> Option<Self> {
    if self.index != other.index || self.many != other.many {
      return None;
    }

    let child = match (self.child, &other.child) {
      (RustChild::Node(a), RustChild::Node(b)) if a == *b => RustChild::Node(a),
      (RustChild::Tokens(mut a), RustChild::Tokens(b)) => {
        a.extend(b);
        a.sort_unstable();
        a.dedup();
        RustChild::Tokens(a)
      }
      _ => return None,
    };

    Some(Self { child, ..self })
  }

  pub(crate) fn repeat(self, other: &Self) -> Option<Self> {
    (self.child == other.child).then_some(Self { many: true, ..self })
  }

  fn select(
    &self,
    f: &mut Formatter,
    find: &str,
    filter: &str,
    argument: &str,
    separator: &str,
  ) -> fmt::Result {
    match (self.many, self.index) {
      (false, 0) => write!(f, ".{find}({argument})"),
      (false, index) => {
        write!(f, ".{filter}({argument}){separator}.nth({index})")
      }
      (true, 0) => write!(f, ".{filter}({argument})"),
      (true, index) => {
        write!(f, ".{filter}({argument}){separator}.skip({index})")
      }
    }
  }
}

impl Display for RustAccessor<'_> {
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
      RustChild::Node(node) => (*node).to_string(),
      RustChild::Tokens(_) => "::langue::SyntaxToken".into(),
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
      RustChild::Node(node) => {
        write!(f, "    self.0.children()")?;
        self.select(
          f,
          "find_map",
          "filter_map",
          &format!("{node}::cast"),
          "",
        )?;
      }
      RustChild::Tokens(kinds) => {
        writeln!(f, "    self")?;
        writeln!(f, "      .0")?;
        writeln!(f, "      .children_with_tokens()")?;
        writeln!(f, "      .filter_map(::langue::SyntaxElement::into_token)")?;

        let predicate = format!(
          "|token| matches!(token.kind(), ::langue::SyntaxKind({}))",
          RustKindPattern(kinds),
        );

        write!(f, "      ")?;
        self.select(f, "find", "filter", &predicate, "\n      ")?;
      }
    }

    writeln!(f)?;
    writeln!(f, "  }}")
  }
}
