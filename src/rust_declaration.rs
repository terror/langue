use super::*;

pub(crate) enum RustDeclaration<'src> {
  Alias {
    name: &'src str,
    target: &'src str,
  },
  Enumeration {
    name: &'src str,
    variants: Vec<(&'src str, Vec<&'src str>)>,
  },
  Structure {
    accessors: Vec<RustAccessor<'src>>,
    kind: SyntaxKind,
    name: &'src str,
  },
  Tokens(Vec<(&'src str, SyntaxKind)>),
}

impl RustDeclaration<'_> {
  fn ast_node(f: &mut Formatter, name: &str) -> fmt::Result {
    writeln!(f)?;
    writeln!(f, "impl ::langue::AstNode for {name} {{")?;
    writeln!(
      f,
      "  fn cast(node: ::langue::SyntaxNode) -> Option<Self> {{"
    )?;
    writeln!(f, "    Self::cast(node)")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  fn syntax(&self) -> &::langue::SyntaxNode {{")?;
    writeln!(f, "    self.syntax()")?;
    writeln!(f, "  }}")?;
    writeln!(f, "}}")
  }
}

impl Display for RustDeclaration<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Alias { name, target } => {
        writeln!(f)?;
        writeln!(f, "pub type {name} = {target};")
      }
      Self::Enumeration { name, variants } => {
        writeln!(f)?;
        writeln!(f, "#[derive(Clone, Debug, Eq, Hash, PartialEq)]")?;
        writeln!(f, "pub enum {name} {{")?;

        for (variant, _) in variants {
          writeln!(f, "  {variant}({variant}),")?;
        }

        writeln!(f, "}}")?;
        writeln!(f)?;
        writeln!(f, "impl {name} {{")?;
        writeln!(f, "  #[must_use]")?;
        writeln!(
          f,
          "  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {{"
        )?;
        writeln!(f, "    match node.kind() {{")?;

        for (variant, leaves) in variants {
          write!(f, "      ")?;

          for (i, leaf) in leaves.iter().enumerate() {
            if i > 0 {
              write!(f, " | ")?;
            }

            write!(f, "{leaf}::KIND")?;
          }

          writeln!(f, " => {variant}::cast(node).map(Self::{variant}),")?;
        }

        writeln!(f, "      _ => None,")?;
        writeln!(f, "    }}")?;
        writeln!(f, "  }}")?;
        writeln!(f)?;
        writeln!(f, "  #[must_use]")?;
        writeln!(f, "  pub fn syntax(&self) -> &::langue::SyntaxNode {{")?;
        writeln!(f, "    match self {{")?;

        for (variant, _) in variants {
          writeln!(f, "      Self::{variant}(node) => node.syntax(),")?;
        }

        writeln!(f, "    }}")?;
        writeln!(f, "  }}")?;
        writeln!(f, "}}")?;

        Self::ast_node(f, name)
      }
      Self::Structure {
        accessors,
        kind,
        name,
      } => {
        writeln!(f)?;
        writeln!(f, "#[derive(Clone, Debug, Eq, Hash, PartialEq)]")?;
        writeln!(f, "pub struct {name}(::langue::SyntaxNode);")?;
        writeln!(f)?;
        writeln!(f, "impl {name} {{")?;
        writeln!(
          f,
          "  pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind({});",
          kind.0
        )?;

        let mut methods = accessors
          .iter()
          .map(|accessor| (accessor.name.as_str(), accessor.to_string()))
          .collect::<Vec<(&str, String)>>();

        methods.push((
          "cast",
          "
  #[must_use]
  pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
    (node.kind() == Self::KIND).then_some(Self(node))
  }
"
          .into(),
        ));

        methods.push((
          "syntax",
          "
  #[must_use]
  pub fn syntax(&self) -> &::langue::SyntaxNode {
    &self.0
  }
"
          .into(),
        ));

        methods.sort_by_key(|(name, _)| *name);

        for (_, method) in methods {
          write!(f, "{method}")?;
        }

        writeln!(f, "}}")?;

        Self::ast_node(f, name)
      }
      Self::Tokens(tokens) => {
        writeln!(f, "pub mod token {{")?;

        for (name, kind) in tokens {
          writeln!(
            f,
            "  pub const {}: ::langue::SyntaxKind = ::langue::SyntaxKind({});",
            name.to_uppercase(),
            kind.0,
          )?;
        }

        writeln!(f, "}}")
      }
    }
  }
}
