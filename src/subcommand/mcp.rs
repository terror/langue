use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Mcp {
  grammar: PathBuf,
}

impl Mcp {
  pub(crate) fn run(self) -> Result {
    let mut server = grammar(&self.grammar, McpServer::new)?;

    messages(&self.grammar, |text| server.messages(text))?;

    let runtime = tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .context(error::Runtime)?;

    runtime.block_on(server.run()).context(error::Mcp)
  }
}
