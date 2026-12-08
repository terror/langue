use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[strum(serialize_all = "kebab-case")]
pub enum Editor {
  Helix,
  Neovim,
  Vscode,
  Zed,
}

impl Editor {
  pub fn package(
    self,
    source: &str,
    root: &str,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    Compilation::run(source, |compilation| match self {
      Self::Helix => HelixConfig::package(compilation, root),
      Self::Neovim => NeovimPlugin::package(compilation),
      Self::Vscode => VscodeExtension::package(compilation),
      Self::Zed => ZedExtension::package(compilation, root),
    })
  }
}
