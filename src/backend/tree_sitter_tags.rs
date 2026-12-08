use super::*;

pub(crate) struct TreeSitterTags<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
}

impl Display for TreeSitterTags<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let captures = TreeSitterCaptures::new(self.context).captures(
      |directive| match directive {
        Directive::Def { kind, .. } => {
          Some(format!("definition.{}", kind.text))
        }
        Directive::Ref { kinds, .. } => match kinds.as_slice() {
          [kind] => Some(format!("reference.{}", kind.text)),
          _ => None,
        },
        _ => None,
      },
    );

    for (pattern, name) in captures {
      writeln!(f, "{} @{name}", pattern.capture("name"))?;
    }

    Ok(())
  }
}
