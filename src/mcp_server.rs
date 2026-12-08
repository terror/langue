use super::*;

#[derive(Deserialize, JsonSchema)]
struct Input {
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Position {
  #[schemars(description = "Byte offset into `text`")]
  offset: usize,
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Sampling {
  count: Option<usize>,
  depth: Option<usize>,
  seed: Option<u64>,
}

pub struct McpServer {
  description: String,
  language: Language,
  tool_router: ToolRouter<Self>,
}

#[tool_router]
impl McpServer {
  #[tool(description = "Check text for syntax and name binding errors")]
  fn check(&self, Parameters(Input { text }): Parameters<Input>) -> String {
    Self::diagnostics(&self.language.analyze(&text).diagnostics)
  }

  #[tool(
    description = "List the tokens and names that can appear at a byte offset"
  )]
  fn complete_at(
    &self,
    Parameters(Position { offset, text }): Parameters<Position>,
  ) -> Result<String, String> {
    let Some(prefix) = text.get(..offset) else {
      return Err(format!("invalid offset {offset}"));
    };

    let prefix =
      prefix.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_');

    let parse = self.language.parse(&text);

    let names = Index::new(&self.language, &parse)
      .visible(&self.language, prefix.len())
      .into_iter()
      .map(|definition| definition.name.clone())
      .collect::<Vec<String>>();

    let tokens = self
      .language
      .parse(prefix)
      .completions
      .into_iter()
      .map(|kind| self.language.name(kind))
      .collect::<Vec<&str>>();

    Ok(json!({ "names": names, "tokens": tokens }).to_string())
  }

  fn describe(source: &str, context: &Context, language: &Language) -> String {
    let grammar = context.grammar();

    let literals = language
      .patterns
      .iter()
      .filter_map(|(_, pattern)| match pattern {
        Pattern::Literal(text) => Some(text.as_str()),
        Pattern::Regex(_) => None,
      })
      .collect::<Vec<&str>>();

    let kinds = grammar
      .kinds
      .iter()
      .map(|kind| kind.name.text)
      .collect::<Vec<&str>>();

    let rules = grammar
      .rules
      .iter()
      .map(|rule| json!({ "labels": rule.labels(), "name": rule.name.text }))
      .collect::<Vec<Value>>();

    let tokens = grammar
      .tokens
      .iter()
      .map(|token| {
        json!({
          "name": token.name.text,
          "pattern": token.regex.contents(),
          "trivia": token.trivia,
        })
      })
      .collect::<Vec<Value>>();

    json!({
      "entry": grammar.entry().map(|rule| rule.name.text),
      "grammar": source,
      "kinds": kinds,
      "literals": literals,
      "name": grammar.name.map(|name| name.text),
      "rules": rules,
      "tokens": tokens,
    })
    .to_string()
  }

  #[tool(
    description = "Describe the language: its grammar, rules, tokens, literals and binding kinds"
  )]
  fn describe_language(&self) -> String {
    self.description.clone()
  }

  fn diagnostics(diagnostics: &[Diagnostic]) -> String {
    Value::Array(
      diagnostics
        .iter()
        .map(|diagnostic| {
          let severity = if diagnostic.is_error() {
            "error"
          } else {
            "warning"
          };

          let range = &diagnostic.range;

          json!({
            "message": diagnostic.message,
            "range": { "end": range.end, "start": range.start },
            "severity": severity,
          })
        })
        .collect(),
    )
    .to_string()
  }

  #[tool(description = "Format text")]
  fn format(
    &self,
    Parameters(Input { text }): Parameters<Input>,
  ) -> Result<String, String> {
    self
      .language
      .format(&text)
      .map_err(|diagnostics| Self::diagnostics(&diagnostics))
  }

  pub fn new(source: &str) -> Result<Self, Vec<Diagnostic>> {
    let grammar = Parser::parse(source)?;

    let context = Context::new(&grammar);

    let language = Language::new(&context)?;

    Ok(Self {
      description: Self::describe(source, &context, &language),
      language,
      tool_router: Self::tool_router(),
    })
  }

  #[tool(
    description = "Parse text and print its syntax tree followed by any syntax errors"
  )]
  fn parse(&self, Parameters(Input { text }): Parameters<Input>) -> String {
    self.language.tree(&self.language.parse(&text)).to_string()
  }

  pub async fn run(self) -> io::Result<()> {
    self
      .serve(rmcp::transport::stdio())
      .await
      .map_err(io::Error::other)?
      .waiting()
      .await
      .map_err(io::Error::other)?;

    Ok(())
  }

  #[tool(description = "Generate random programs that parse without errors")]
  fn sample(
    &self,
    Parameters(Sampling { count, depth, seed }): Parameters<Sampling>,
  ) -> Result<String, String> {
    let count = count.unwrap_or(1);

    let samples = Sampler::new(
      &self.language,
      seed.unwrap_or_else(|| fastrand::u64(..)),
      depth.unwrap_or(8),
    )
    .samples(count);

    if samples.len() < count {
      return Err("failed to generate a valid sample".into());
    }

    Ok(json!(samples).to_string())
  }
}

#[allow(clippy::unused_async_trait_impl)]
#[tool_handler(router = self.tool_router)]
impl ServerHandler for McpServer {
  fn get_info(&self) -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
      .with_server_info(Implementation::new(
        "langue",
        env!("CARGO_PKG_VERSION"),
      ))
  }
}
