use super::*;

#[derive(Serialize, JsonSchema)]
struct Completions {
  names: Vec<String>,
  tokens: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
struct Continuation {
  text: String,
  #[schemars(description = "Candidate continuations to check")]
  tokens: Option<Vec<String>>,
}

#[derive(Clone, Serialize, JsonSchema)]
struct Description {
  entry: Option<String>,
  grammar: String,
  kinds: Vec<String>,
  literals: Vec<String>,
  name: String,
  rules: Vec<RuleDescription>,
  tokens: Vec<TokenDescription>,
}

#[derive(Deserialize, JsonSchema)]
struct Extraction {
  #[schemars(description = "Byte offset of the end of the selection")]
  end: usize,
  #[schemars(description = "Name of the new variable")]
  name: String,
  #[schemars(description = "Byte offset of the start of the selection")]
  start: usize,
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Fork {
  base: String,
  ours: String,
  theirs: String,
}

#[derive(Deserialize, JsonSchema)]
struct Grep {
  #[schemars(
    description = "Pattern written in the language, with `$name` metavariables matching one node and `$$$name` ellipses matching any number of siblings"
  )]
  pattern: String,
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Input {
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Output {
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Position {
  #[schemars(description = "Byte offset into `text`")]
  offset: usize,
  text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Reduction {
  #[schemars(
    description = "Keep only candidates with a diagnostic with exactly this message"
  )]
  message: Option<String>,
  #[schemars(description = "Keep only candidates that match this pattern")]
  pattern: Option<String>,
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Resolution {
  definition: Symbol,
  references: Vec<Span>,
}

#[derive(Serialize, JsonSchema)]
struct Rewritten {
  #[schemars(description = "New texts of the files that changed, by path")]
  files: BTreeMap<String, String>,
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

#[derive(Deserialize, JsonSchema)]
struct Sources {
  #[schemars(description = "Texts of the files in the project, by path")]
  files: BTreeMap<String, String>,
  pattern: String,
  #[schemars(
    description = "Replacement text, in which metavariables from the pattern are replaced with the text they matched"
  )]
  replacement: String,
}

#[derive(Deserialize, JsonSchema)]
struct Substitution {
  pattern: String,
  #[schemars(
    description = "Replacement text, in which metavariables from the pattern are replaced with the text they matched"
  )]
  replacement: String,
  text: String,
}

#[derive(Serialize, JsonSchema)]
struct Symbol {
  kind: String,
  name: String,
  range: Span,
}

#[derive(Clone, Serialize, JsonSchema)]
struct TokenDescription {
  name: String,
  pattern: String,
  trivia: bool,
}

#[derive(Deserialize, JsonSchema)]
struct Versions {
  new: String,
  old: String,
}

pub struct McpServer {
  description: Description,
  language: Language,
  tool_router: ToolRouter<Self>,
}

#[tool_router]
impl McpServer {
  fn apply(mut text: String, edits: &[Edit]) -> String {
    for edit in edits.iter().rev() {
      edit.apply(&mut text);
    }

    text
  }

  #[tool(description = "Check text for syntax and name binding errors")]
  fn check(
    &self,
    Parameters(Input { text }): Parameters<Input>,
  ) -> Json<Diagnostics> {
    let analysis = Analysis::new(&self.language, &text);

    Json(Diagnostics::new(
      &text,
      &self
        .language
        .repair(&text, &analysis.parse, &analysis.diagnostics),
    ))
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

  #[tool(
    description = "Check whether text can be extended to a valid program, and list the tokens and candidate continuations that may follow it"
  )]
  fn decode(
    &self,
    Parameters(Continuation { text, tokens }): Parameters<Continuation>,
  ) -> Result<Json<Decoding>, String> {
    Decoding::new(&self.language, &text, &tokens.unwrap_or_default())
      .map(Json)
      .ok_or_else(|| "lexer is too large to decode".into())
  }

  fn describe(
    source: &str,
    language: &Language,
    summary: Summary,
  ) -> Description {
    Description {
      entry: summary.entry,
      grammar: source.to_string(),
      kinds: summary.kinds,
      literals: language.literals().map(str::to_string).collect(),
      name: summary.name,
      rules: summary
        .rules
        .into_iter()
        .map(|rule| RuleDescription {
          labels: rule.labels,
          name: rule.name,
        })
        .collect(),
      tokens: summary
        .tokens
        .into_iter()
        .map(|token| TokenDescription {
          name: token.name,
          pattern: token.pattern,
          trivia: token.trivia,
        })
        .collect(),
    }
  }

  #[tool(
    description = "Describe the language: its grammar, rules, tokens, literals and binding kinds"
  )]
  fn describe_language(&self) -> Json<Description> {
    Json(self.description.clone())
  }

  #[tool(
    description = "List syntax nodes and tokens inserted, deleted or updated between two versions of a text, ignoring whitespace and comments"
  )]
  fn diff(
    &self,
    Parameters(Versions { new, old }): Parameters<Versions>,
  ) -> Json<Changes> {
    let changes = diff(&self.language, &old, &new);

    Json(Changes::new(&self.language, &old, &new, &changes))
  }

  #[tool(
    description = "Move the expression in a selection into a new variable defined before it, and replace the selection with a reference to it"
  )]
  fn extract(
    &self,
    Parameters(Extraction {
      end,
      name,
      start,
      text,
    }): Parameters<Extraction>,
  ) -> Result<Json<Output>, String> {
    let parse = self.language.parse(&text);

    let edits = Semantics::new(&self.language, &parse)
      .extract(start..end, &name)
      .ok_or_else(|| format!("cannot extract {start}..{end} into `{name}`"))?;

    Ok(Json(Output {
      text: Self::apply(text, &edits),
    }))
  }

  #[tool(description = "Format text")]
  fn format(
    &self,
    Parameters(Input { text }): Parameters<Input>,
  ) -> Result<Json<Formatted>, Json<Formatted>> {
    let result = langue_fmt::format(&self.language, &text);

    let formatted = Json(Formatted::new(&text, &result));

    if result.is_ok() {
      Ok(formatted)
    } else {
      Err(formatted)
    }
  }

  #[tool(
    description = "Find the nodes that match a pattern, with the ranges and text of each match and its metavariables"
  )]
  fn grep(
    &self,
    Parameters(Grep { pattern, text }): Parameters<Grep>,
  ) -> Result<Json<Matches>, Json<Diagnostics>> {
    let search = Search::new(&self.language, &pattern)
      .map_err(|diagnostics| Json(Diagnostics::new(&pattern, &diagnostics)))?;

    let mut matches = Matches::default();

    for found in search.find(&self.language.parse(&text).syntax()) {
      matches.push(None, &text, &found);
    }

    Ok(Json(matches))
  }

  #[tool(
    description = "Replace each reference to the variable named at a byte offset with its value, and delete its definition"
  )]
  fn inline(
    &self,
    Parameters(Position { offset, text }): Parameters<Position>,
  ) -> Result<Json<Output>, String> {
    let parse = self.language.parse(&text);

    let error = || format!("cannot inline at offset {offset}");

    let token = TextSize::try_from(offset)
      .ok()
      .and_then(|offset| parse.syntax().token_at_offset(offset).right_biased())
      .ok_or_else(error)?;

    let edits = Semantics::new(&self.language, &parse)
      .inline(&token)
      .ok_or_else(error)?;

    Ok(Json(Output {
      text: Self::apply(text, &edits),
    }))
  }

  #[tool(
    description = "Merge two versions of a text that diverged from a common base, structurally and carrying renames to new references, marking conflicts with <<<<<<< ours, ======= and >>>>>>> theirs"
  )]
  fn merge(
    &self,
    Parameters(Fork { base, ours, theirs }): Parameters<Fork>,
  ) -> Json<Merged> {
    Json(merge(&self.language, &base, &ours, &theirs).into())
  }

  pub fn messages(&mut self, text: &str) -> Vec<Diagnostic> {
    self.language.messages(text)
  }

  pub fn new(source: &str) -> Result<Self, Vec<Diagnostic>> {
    let language = source.parse::<Language>()?;

    let summary = Summary::new(source)?;

    Ok(Self {
      description: Self::describe(source, &language, summary),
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

    Json(SyntaxTree::new(&self.language, &text, &parse))
  }

  #[tool(
    description = "Shrink text to a smaller one that still has a diagnostic with a given message, or still matches a pattern, or both"
  )]
  fn reduce(
    &self,
    Parameters(Reduction {
      message,
      pattern,
      text,
    }): Parameters<Reduction>,
  ) -> Result<Json<Output>, String> {
    if message.is_none() && pattern.is_none() {
      return Err("expected `message` or `pattern`".into());
    }

    let search = pattern
      .map(|pattern| Search::new(&self.language, &pattern))
      .transpose()
      .map_err(|_| "invalid pattern".to_owned())?;

    let interesting = |candidate: &str| {
      let parse = self.language.parse(candidate);

      let matched = search
        .as_ref()
        .is_none_or(|search| !search.find(&parse.syntax()).is_empty());

      let diagnosed = message.as_ref().is_none_or(|message| {
        Analysis::new(&self.language, candidate)
          .diagnostics
          .iter()
          .any(|diagnostic| diagnostic.message == *message)
      });

      matched && diagnosed
    };

    if !interesting(&text) {
      return Err("text is not interesting".into());
    }

    Ok(Json(Output {
      text: Reducer::new(&self.language).reduce(&text, interesting),
    }))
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

  #[tool(
    description = "Replace each match of a pattern, adding brackets where precedence needs them and renaming names the replacement declares where they would capture names in the matched text"
  )]
  fn rewrite(
    &self,
    Parameters(Substitution {
      pattern,
      replacement,
      text,
    }): Parameters<Substitution>,
  ) -> Result<Json<Output>, Json<Diagnostics>> {
    let search = Search::new(&self.language, &pattern)
      .map_err(|diagnostics| Json(Diagnostics::new(&pattern, &diagnostics)))?;

    let rewrite = match search.rewrite(&text, &replacement) {
      Ok(rewrite) => rewrite,
      Err(RewriteError::Replacement(diagnostics)) => {
        return Err(Json(Diagnostics::new(&replacement, &diagnostics)));
      }
      Err(RewriteError::Syntax { errors, output }) => {
        return Err(Json(Diagnostics::new(&output, &errors)));
      }
    };

    let rewrite = hygiene(&self.language, &text, rewrite)
      .map_err(|diagnostics| Json(Diagnostics::new(&text, &diagnostics)))?;

    Ok(Json(Output {
      text: rewrite.output,
    }))
  }

  #[tool(
    description = "Rewrite every match of a structural pattern across a project of files, adding imports for names the replacement brings in and checking that every reference resolves as before"
  )]
  fn rewrite_files(
    &self,
    Parameters(Sources {
      files,
      pattern,
      replacement,
    }): Parameters<Sources>,
  ) -> Result<Json<Rewritten>, Json<Diagnostics>> {
    let search = Search::new(&self.language, &pattern)
      .map_err(|diagnostics| Json(Diagnostics::new(&pattern, &diagnostics)))?;

    let mut workspace = Workspace::new(&self.language);

    let mut keys = BTreeMap::new();

    for (key, text) in files {
      let path = Path::new(&key);
      keys.insert(Workspace::normalize(path), key.clone());
      workspace.insert(&self.language, path, text);
    }

    let rewritten =
      match workspace.rewrite(&self.language, &search, &replacement) {
        Ok(rewritten) => rewritten,
        Err(ProjectRewriteError::Replacement(diagnostics)) => {
          return Err(Json(Diagnostics::new(&replacement, &diagnostics)));
        }
        Err(ProjectRewriteError::Files(files)) => {
          let files = files
            .iter()
            .map(|(path, text, diagnostics)| {
              (path.as_path(), text.as_str(), diagnostics.clone())
            })
            .collect::<Vec<(&Path, &str, Vec<Diagnostic>)>>();

          return Err(Json(Diagnostics::files(&files, &workspace.files())));
        }
      };

    Ok(Json(Rewritten {
      files: rewritten
        .into_iter()
        .filter_map(|(path, text)| Some((keys.get(&path)?.clone(), text)))
        .collect(),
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
