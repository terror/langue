use super::*;

#[derive(Serialize, JsonSchema)]
struct Completions {
  names: Vec<String>,
  tokens: Vec<String>,
}

#[derive(Clone, Serialize, JsonSchema)]
struct Description {
  entry: Option<String>,
  grammar: String,
  kinds: Vec<String>,
  literals: Vec<String>,
  name: Option<String>,
  rules: Vec<RuleDescription>,
  tokens: Vec<TokenDescription>,
}

#[derive(Serialize, JsonSchema)]
struct Diagnostics {
  diagnostics: Vec<Problem>,
}

#[derive(Serialize, JsonSchema)]
struct Formatted {
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Input {
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Node {
  #[serde(skip_serializing_if = "Option::is_none")]
  children: Option<Vec<Node>>,
  kind: String,
  range: Span,
  #[serde(skip_serializing_if = "Option::is_none")]
  text: Option<String>,
}

impl Node {
  fn new(language: &Language, element: SyntaxElement) -> Self {
    let kind = language.name(element.kind()).to_string();

    let range = Range::<usize>::from(element.text_range()).into();

    match element {
      SyntaxElement::Node(node) => Self {
        children: Some(
          node
            .children_with_tokens()
            .map(|child| Self::new(language, child))
            .collect(),
        ),
        kind,
        range,
        text: None,
      },
      SyntaxElement::Token(token) => Self {
        children: None,
        kind,
        range,
        text: Some(token.text().to_string()),
      },
    }
  }
}

#[derive(Deserialize, JsonSchema)]
struct Position {
  #[schemars(description = "Byte offset into `text`")]
  offset: usize,
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Problem {
  message: String,
  range: Span,
  severity: &'static str,
}

impl From<&Diagnostic> for Problem {
  fn from(diagnostic: &Diagnostic) -> Self {
    Self {
      message: diagnostic.message.clone(),
      range: diagnostic.range.clone().into(),
      severity: if diagnostic.is_error() {
        "error"
      } else {
        "warning"
      },
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Resolution {
  definition: Symbol,
  references: Vec<Span>,
}

#[derive(Clone, Serialize, JsonSchema)]
struct RuleDescription {
  labels: Vec<String>,
  name: String,
}

#[derive(Serialize, JsonSchema)]
struct Samples {
  samples: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
struct Sampling {
  count: Option<usize>,
  depth: Option<usize>,
  seed: Option<u64>,
}

#[derive(Serialize, JsonSchema)]
struct Span {
  end: usize,
  start: usize,
}

impl From<Range<usize>> for Span {
  fn from(range: Range<usize>) -> Self {
    Self {
      end: range.end,
      start: range.start,
    }
  }
}

#[derive(Serialize, JsonSchema)]
struct Symbol {
  kind: String,
  name: String,
  range: Span,
}

#[derive(Serialize, JsonSchema)]
struct SyntaxTree {
  diagnostics: Vec<Problem>,
  tree: Node,
}

#[derive(Clone, Serialize, JsonSchema)]
struct TokenDescription {
  name: String,
  pattern: String,
  trivia: bool,
}

pub struct McpServer {
  description: Description,
  language: Language,
  tool_router: ToolRouter<Self>,
}

#[tool_router]
impl McpServer {
  #[tool(description = "Check text for syntax and name binding errors")]
  fn check(
    &self,
    Parameters(Input { text }): Parameters<Input>,
  ) -> Json<Diagnostics> {
    Self::diagnostics(&self.language.analyze(&text).diagnostics)
  }

  #[tool(
    description = "List the tokens and names that can appear at a byte offset"
  )]
  fn complete_at(
    &self,
    Parameters(Position { offset, text }): Parameters<Position>,
  ) -> Result<Json<Completions>, String> {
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
      .map(|kind| self.language.name(kind).to_string())
      .collect::<Vec<String>>();

    Ok(Json(Completions { names, tokens }))
  }

  fn describe(
    source: &str,
    context: &Context,
    language: &Language,
  ) -> Description {
    let grammar = context.grammar();

    let literals = language
      .patterns
      .iter()
      .filter_map(|(_, pattern)| match pattern {
        Pattern::Literal(text) => Some(text.clone()),
        Pattern::Regex(_) => None,
      })
      .collect();

    let kinds = grammar
      .kinds
      .iter()
      .map(|kind| kind.name.text.to_string())
      .collect();

    let rules = grammar
      .rules
      .iter()
      .map(|rule| RuleDescription {
        labels: rule.labels().into_iter().map(str::to_string).collect(),
        name: rule.name.text.to_string(),
      })
      .collect();

    let tokens = grammar
      .tokens
      .iter()
      .map(|token| TokenDescription {
        name: token.name.text.to_string(),
        pattern: token.regex.contents().to_string(),
        trivia: token.trivia,
      })
      .collect();

    Description {
      entry: grammar.entry().map(|rule| rule.name.text.to_string()),
      grammar: source.to_string(),
      kinds,
      literals,
      name: grammar.name.map(|name| name.text.to_string()),
      rules,
      tokens,
    }
  }

  #[tool(
    description = "Describe the language: its grammar, rules, tokens, literals and binding kinds"
  )]
  fn describe_language(&self) -> Json<Description> {
    Json(self.description.clone())
  }

  fn diagnostics(diagnostics: &[Diagnostic]) -> Json<Diagnostics> {
    Json(Diagnostics {
      diagnostics: diagnostics.iter().map(Problem::from).collect(),
    })
  }

  #[tool(description = "Format text")]
  fn format(
    &self,
    Parameters(Input { text }): Parameters<Input>,
  ) -> Result<Json<Formatted>, Json<Diagnostics>> {
    match self.language.format(&text) {
      Ok(text) => Ok(Json(Formatted { text })),
      Err(diagnostics) => Err(Self::diagnostics(&diagnostics)),
    }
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
    description = "Parse text into a tree of nodes and tokens with byte ranges, and list any syntax errors"
  )]
  fn parse(
    &self,
    Parameters(Input { text }): Parameters<Input>,
  ) -> Json<SyntaxTree> {
    let parse = self.language.parse(&text);

    Json(SyntaxTree {
      diagnostics: parse.errors.iter().map(Problem::from).collect(),
      tree: Node::new(&self.language, parse.syntax().into()),
    })
  }

  #[tool(
    description = "Find the definition of the name at a byte offset and all references to it"
  )]
  fn resolve(
    &self,
    Parameters(Position { offset, text }): Parameters<Position>,
  ) -> Result<Json<Resolution>, String> {
    let parse = self.language.parse(&text);

    let index = Index::new(&self.language, &parse);

    let Some(target) = index.definition_at(offset) else {
      return Err(format!("no definition found at offset {offset}"));
    };

    let definition = &index.definitions[target];

    let references = index
      .references
      .iter()
      .filter(|reference| reference.resolved == Some(target))
      .map(|reference| reference.range.clone().into())
      .collect();

    Ok(Json(Resolution {
      definition: Symbol {
        kind: definition.kind(&self.language).name.clone(),
        name: definition.name.clone(),
        range: definition.range.clone().into(),
      },
      references,
    }))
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
  ) -> Result<Json<Samples>, String> {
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

    Ok(Json(Samples { samples }))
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
