use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[strum(serialize_all = "kebab-case")]
pub enum Editor {
  Vscode,
}

impl Editor {
  pub fn package(self, source: &str) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    let grammar = Parser::parse(source)?;

    let context = Context::new(&grammar);

    let language = Language::new(&context)?;

    match self {
      Self::Vscode => VscodeExtension::package(source, &context, &language),
    }
  }
}
