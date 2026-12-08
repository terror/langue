use super::*;

pub(crate) enum RustDeclaration<'src> {
  Alias {
    name: &'src str,
    target: &'src str,
  },
  Enumeration {
    name: &'src str,
    shorthand: Option<String>,
    variants: Vec<(&'src str, Vec<&'src str>)>,
  },
  Language {
    grammar: &'src str,
    messages: Option<&'src str>,
  },
  Structure {
    accessors: Vec<RustAccessor<'src>>,
    constructor: Option<RustConstructor<'src>>,
    kind: SyntaxKind,
    name: &'src str,
    shorthand: Option<String>,
  },
  Tokens(Vec<(&'src str, SyntaxKind)>),
}

impl RustDeclaration<'_> {
  const QUOTE: &str = "
  #[must_use]
  pub fn quote(
    template: &str,
    splices: &[(&str, ::std::string::String)],
  ) -> Option<Self> {
    let node = language().quote(template, splices, Self::cast)?;

    let text = ::langue::format_node(language(), node.syntax()).ok()?;

    language().quote(&text, &[], Self::cast)
  }
";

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

  fn element(f: &mut Formatter, name: &str) -> fmt::Result {
    writeln!(f)?;
    writeln!(f, "impl From<{name}> for ::langue::SyntaxElement {{")?;
    writeln!(f, "  fn from(node: {name}) -> Self {{")?;
    writeln!(f, "    node.syntax().clone().into()")?;
    writeln!(f, "  }}")?;
    writeln!(f, "}}")
  }

  fn splice(
    f: &mut Formatter,
    name: &str,
    shorthand: Option<&str>,
  ) -> fmt::Result {
    writeln!(f)?;
    writeln!(f, "impl ::langue::Splice for {name} {{")?;
    writeln!(f, "  fn splice(&self) -> ::std::string::String {{")?;
    writeln!(f, "    self.syntax().to_string()")?;
    writeln!(f, "  }}")?;
    writeln!(f, "}}")?;

    let Some(shorthand) = shorthand else {
      return Ok(());
    };

    writeln!(f)?;
    writeln!(f, "#[allow(unused_macros)]")?;
    writeln!(f, "macro_rules! {shorthand} {{")?;
    writeln!(
      f,
      "  ($template:literal $(, $name:ident = $value:expr)* $(,)?) => {{"
    )?;
    writeln!(f, "    {name}::quote(")?;
    writeln!(f, "      $template,")?;
    writeln!(
      f,
      "      &[$((stringify!($name), ::langue::Splice::splice(&$value))),*],"
    )?;
    writeln!(f, "    )")?;
    writeln!(
      f,
      "    .expect(concat!(\"`\", $template, \"` does not parse as `{name}`\"))"
    )?;
    writeln!(f, "  }};")?;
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
      Self::Enumeration {
        name,
        shorthand,
        variants,
      } => {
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
        write!(f, "{}", Self::QUOTE)?;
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

        Self::ast_node(f, name)?;

        Self::element(f, name)?;

        for (variant, _) in variants {
          writeln!(f)?;
          writeln!(f, "impl From<{variant}> for {name} {{")?;
          writeln!(f, "  fn from(node: {variant}) -> Self {{")?;
          writeln!(f, "    Self::{variant}(node)")?;
          writeln!(f, "  }}")?;
          writeln!(f, "}}")?;
        }

        Self::splice(f, name, shorthand.as_deref())
      }
      Self::Language { grammar, messages } => {
        writeln!(f)?;
        writeln!(f, "#[must_use]")?;
        writeln!(f, "pub fn language() -> &'static ::langue::Language {{")?;
        writeln!(
          f,
          "  static LANGUAGE: ::std::sync::OnceLock<::langue::Language> ="
        )?;
        writeln!(f, "    ::std::sync::OnceLock::new();")?;
        writeln!(f)?;
        writeln!(f, "  LANGUAGE.get_or_init(|| {{")?;

        let Some(messages) = messages else {
          writeln!(f, "    {}", quote(grammar, '"'))?;
          writeln!(f, "      .parse::<::langue::Language>()")?;
          writeln!(f, "      .expect(\"grammar is valid\")")?;
          writeln!(f, "  }})")?;
          return writeln!(f, "}}");
        };

        writeln!(f, "    let mut language = {}", quote(grammar, '"'))?;
        writeln!(f, "      .parse::<::langue::Language>()")?;
        writeln!(f, "      .expect(\"grammar is valid\");")?;
        writeln!(f)?;
        writeln!(f, "    assert!(")?;
        writeln!(
          f,
          "      language.messages({}).is_empty(),",
          quote(messages, '"')
        )?;
        writeln!(f, "      \"messages are valid\"")?;
        writeln!(f, "    );")?;
        writeln!(f)?;
        writeln!(f, "    language")?;
        writeln!(f, "  }})")?;
        writeln!(f, "}}")
      }
      Self::Structure {
        accessors,
        constructor,
        kind,
        name,
        shorthand,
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

        methods.push(("quote", Self::QUOTE.into()));

        if let Some(constructor) = constructor {
          methods.push(constructor.method(name));
        }

        methods.sort_by_key(|(name, _)| *name);

        for (_, method) in methods {
          write!(f, "{method}")?;
        }

        writeln!(f, "}}")?;

        Self::ast_node(f, name)?;

        Self::element(f, name)?;

        if let Some(constructor) = constructor
          && !constructor.flat()
        {
          write!(f, "{}", constructor.builder(name))?;
        }

        Self::splice(f, name, shorthand.as_deref())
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
