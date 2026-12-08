use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[strum(serialize_all = "kebab-case")]
pub enum Editor {
  Helix,
  Neovim,
  Vscode,
  VscodeWasm,
  Zed,
}

impl Editor {
  pub fn package(
    self,
    source: &str,
    messages: Option<&str>,
    languages: &[(String, String)],
    root: &str,
    server: Option<&str>,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    Compilation::run(source, messages, languages, |compilation| match self {
      Self::Helix => HelixConfig::package(compilation, root, server),
      Self::Neovim => NeovimPlugin::package(compilation, server),
      Self::Vscode => VscodeExtension::package(compilation, server),
      Self::VscodeWasm => VscodeWasmExtension::package(compilation, server),
      Self::Zed => ZedExtension::package(compilation, root, server),
    })
  }
}
