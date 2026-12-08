use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct RustConstructor<'src> {
  pub(crate) parameters: Vec<RustParameter<'src>>,
  pub(crate) template: String,
}

impl Display for RustConstructor<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(f)?;
    writeln!(f, "  #[must_use]")?;
    writeln!(f, "  pub fn new(")?;

    for RustParameter { name, node } in &self.parameters {
      match node {
        Some(node) => writeln!(f, "    {name}: impl Into<{node}>,")?,
        None => writeln!(f, "    {name}: impl ::langue::Splice,")?,
      }
    }

    writeln!(f, "  ) -> Option<Self> {{")?;
    writeln!(f, "    Self::quote(")?;
    writeln!(f, "      {},", quote(&self.template, '"'))?;
    writeln!(f, "      &[")?;

    for RustParameter { name, node } in &self.parameters {
      let value = match node {
        Some(node) => format!("&Into::<{node}>::into({name})"),
        None => format!("&{name}"),
      };

      writeln!(
        f,
        "        ({}, ::langue::Splice::splice({value})),",
        quote(name, '"'),
      )?;
    }

    writeln!(f, "      ],")?;
    writeln!(f, "    )")?;
    writeln!(f, "  }}")
  }
}
