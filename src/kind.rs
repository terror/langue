use super::*;

#[derive(Debug)]
pub(crate) struct Kind {
  pub(crate) builtins: HashSet<String>,
  pub(crate) exported: bool,
  pub(crate) name: String,
  pub(crate) visibility: Visibility,
  pub(crate) warn_unused: bool,
}

impl Kind {
  #[cfg(feature = "server")]
  pub(crate) fn symbol_kind(&self) -> lsp_types::SymbolKind {
    match self.name.as_str() {
      "class" => lsp_types::SymbolKind::CLASS,
      "constant" => lsp_types::SymbolKind::CONSTANT,
      "enum" => lsp_types::SymbolKind::ENUM,
      "field" => lsp_types::SymbolKind::FIELD,
      "function" => lsp_types::SymbolKind::FUNCTION,
      "interface" => lsp_types::SymbolKind::INTERFACE,
      "method" => lsp_types::SymbolKind::METHOD,
      "module" => lsp_types::SymbolKind::MODULE,
      "struct" | "type" => lsp_types::SymbolKind::STRUCT,
      _ => lsp_types::SymbolKind::VARIABLE,
    }
  }
}
