use super::*;

pub(crate) struct TreeSitterConfig<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
}

impl Display for TreeSitterConfig<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let name = self.grammar.name.ok_or(fmt::Error)?.text;

    writeln!(f, "{{")?;
    writeln!(
      f,
      "  \"$schema\": \"https://tree-sitter.github.io/tree-sitter/assets/schemas/config.schema.json\","
    )?;
    writeln!(f, "  \"grammars\": [")?;
    writeln!(f, "    {{")?;
    writeln!(f, "      \"name\": \"{name}\",")?;
    writeln!(f, "      \"scope\": \"source.{name}\",")?;
    writeln!(f, "      \"file-types\": [")?;
    writeln!(f, "        \"{name}\"")?;
    writeln!(f, "      ],")?;
    writeln!(f, "      \"injection-regex\": \"^{name}$\",")?;
    writeln!(f, "      \"highlights\": \"queries/highlights.scm\",")?;
    writeln!(f, "      \"locals\": \"queries/locals.scm\",")?;
    writeln!(f, "      \"tags\": \"queries/tags.scm\"")?;
    writeln!(f, "    }}")?;
    writeln!(f, "  ],")?;
    writeln!(f, "  \"metadata\": {{")?;
    writeln!(f, "    \"version\": \"0.1.0\"")?;
    writeln!(f, "  }}")?;
    writeln!(f, "}}")
  }
}
