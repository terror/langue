use super::*;

pub(crate) struct TreeSitterLocals<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
}

impl Display for TreeSitterLocals<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for scope in self.context.scope_nodes() {
      writeln!(f, "({scope}) @local.scope")?;
    }

    let captures = TreeSitterCaptures::new(self.context).captures(
      |directive| match directive {
        Directive::Def {
          placement: None, ..
        } => Some("local.definition".into()),
        Directive::Ref { member: None, .. } => Some("local.reference".into()),
        _ => None,
      },
    );

    for (pattern, name) in captures {
      writeln!(f, "{}", pattern.capture(&name))?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn inline() {
    let grammar = Parser::parse(
      "grammar foo; kind bar: hoisted; token baz = /baz/; Qux = Quux; Quux @inline = baz @def(bar) Quux?;",
    )
    .unwrap();

    assert_eq!(
      TreeSitterLocals {
        context: &Context::new(&grammar),
      }
      .to_string(),
      "(Qux (baz) @local.definition)\n",
    );
  }
}
