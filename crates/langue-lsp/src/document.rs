use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Document {
  embeddings: Embeddings,
  index: Index,
  pub(crate) parse: Parse,
  rope: Rope,
}

impl Document {
  fn builtins(
    language: &Language,
    parse: &Parse,
  ) -> Vec<lsp_types::CompletionItem> {
    if Self::member(parse) {
      return Vec::new();
    }

    let mut builtins = language
      .kinds
      .iter()
      .flat_map(|kind| kind.builtins.iter().map(move |name| (name, &kind.name)))
      .collect::<Vec<(&String, &String)>>();

    builtins.sort();

    builtins.dedup_by_key(|(name, _)| *name);

    builtins
      .into_iter()
      .map(|(name, kind)| lsp_types::CompletionItem {
        detail: Some(kind.clone()),
        label: name.clone(),
        ..lsp_types::CompletionItem::default()
      })
      .collect()
  }

  pub(crate) fn call_item(
    &self,
    language: &Language,
    definition: usize,
    uri: &lsp_types::Url,
  ) -> lsp_types::CallHierarchyItem {
    let definition = &self.index.definitions[definition];

    lsp_types::CallHierarchyItem {
      data: None,
      detail: None,
      kind: symbol_kind(definition.kind(language)),
      name: definition.name.clone(),
      range: self.lsp_range(definition.node.clone()),
      selection_range: self.lsp_range(definition.range.clone()),
      tags: None,
      uri: uri.clone(),
    }
  }

  fn caller(&self, range: &Range<usize>) -> Option<usize> {
    self
      .index
      .definitions
      .iter()
      .enumerate()
      .filter(|(_, definition)| {
        definition.range != *range && within(range, &definition.node)
      })
      .min_by_key(|(_, definition)| definition.node.len())
      .map(|(caller, _)| caller)
  }

  pub(crate) fn change(
    &mut self,
    language: &Language,
    changes: Vec<lsp_types::TextDocumentContentChangeEvent>,
  ) {
    let edits = changes
      .into_iter()
      .map(|change| {
        let edit = self.rope.edit(change);
        self.rope.apply(&edit);
        edit
      })
      .collect::<Vec<Edit>>();

    let text = self.rope.to_string();

    let (parse, index) = match edits.as_slice() {
      [] => return,
      [edit] => {
        let parse = language.reparse(&self.parse, edit, &text);
        let index =
          mem::take(&mut self.index).update(language, &self.parse, &parse);
        (parse, index)
      }
      _ => {
        let parse = language.parse(&text);
        let index = Index::new(language, &parse);
        (parse, index)
      }
    };

    self.embeddings =
      Embeddings::new(language, &parse, &text, &self.embeddings);

    self.parse = parse;

    self.index = index;
  }

  pub(crate) fn code_actions(
    &self,
    language: &Language,
    diagnostics: &[Diagnostic],
    range: lsp_types::Range,
    uri: &lsp_types::Url,
    exports: Exports,
    creates: bool,
  ) -> Vec<lsp_types::CodeActionOrCommand> {
    let start = self.rope.lsp_position_to_byte(range.start);

    let end = self.rope.lsp_position_to_byte(range.end);

    let diagnostics = diagnostics
      .iter()
      .filter(|diagnostic| {
        diagnostic.range.start <= end && start <= diagnostic.range.end
      })
      .cloned()
      .collect::<Vec<Diagnostic>>();
    language
      .repair(&self.rope.to_string(), &self.parse, &diagnostics)
      .iter()
      .flat_map(|diagnostic| {
        diagnostic
          .code_actions(&self.rope, uri, exports)
          .into_iter()
          .chain(self.import_actions(language, diagnostic, uri, exports))
      })
      .chain(self.extract(language, start..end, uri))
      .chain(self.inline(language, start, uri))
      .chain(self.relocations(language, start, uri, exports, creates))
      .collect()
  }

  fn comment_folding_ranges(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::FoldingRange> {
    let comment = language.highlights.index("comment");

    let mut runs = Vec::new();

    let mut run = None::<(u32, u32)>;

    for (kind, text, start) in self.parse.tokens() {
      if !language.trivia(kind) {
        runs.extend(run.take());
        continue;
      }

      if comment.is_none() || language.highlights.get(kind) != comment {
        continue;
      }

      let (first, last) = self.lines(start..start + text.len());

      run = match run {
        Some((start, end)) if first <= end + 1 => Some((start, last)),
        _ => {
          runs.extend(run);
          Some((first, last))
        }
      };
    }

    runs.extend(run);

    runs
      .into_iter()
      .filter(|(start, end)| start < end)
      .map(|(start_line, end_line)| lsp_types::FoldingRange {
        end_line,
        kind: Some(lsp_types::FoldingRangeKind::Comment),
        start_line,
        ..lsp_types::FoldingRange::default()
      })
      .collect()
  }

  fn complete<'a>(
    language: &Language,
    index: &'a Index,
    prefix: &str,
    visible: &dyn Fn() -> Vec<&'a DefinitionData>,
    members: &dyn Fn(usize) -> Vec<&'a DefinitionData>,
  ) -> Vec<lsp_types::CompletionItem> {
    let prefix =
      prefix.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_');

    let parse = language.parse(prefix);

    let mut seen = HashSet::new();

    let names =
      Self::names(index, language, &parse, prefix.len(), visible, members)
        .into_iter()
        .filter(|definition| seen.insert(definition.name.as_str()))
        .map(|definition| lsp_types::CompletionItem {
          detail: Some(definition.kind(language).name.clone()),
          label: definition.name.clone(),
          ..lsp_types::CompletionItem::default()
        });

    let builtins = Self::builtins(language, &parse);

    let keywords = parse
      .completions
      .into_iter()
      .filter_map(|kind| language.keyword(kind))
      .map(|keyword| lsp_types::CompletionItem {
        kind: Some(lsp_types::CompletionItemKind::KEYWORD),
        label: keyword.into(),
        ..lsp_types::CompletionItem::default()
      });

    names.chain(builtins).chain(keywords).collect()
  }

  pub(crate) fn completions(
    &self,
    language: &Language,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::CompletionItem> {
    let offset = self.rope.lsp_position_to_byte(position);

    let path = self.embeddings.at(offset);

    let embedded = path.last().and_then(|(embeddings, run)| {
      let language =
        path
          .iter()
          .try_fold(language, |language, (embeddings, run)| {
            language.embedded(&embeddings.embeddings[*run].language)
          })?;

      Some((language, *embeddings, *run))
    });

    if let Some((language, embeddings, run)) = embedded {
      let embedding = &embeddings.embeddings[run];

      let start = Embeddings::base(&path) + embedding.range.start;

      let text = embedding.parse.syntax().to_string();

      let others = || {
        embeddings
          .embeddings
          .iter()
          .enumerate()
          .filter(|(other, _)| !language.imports && *other != run)
          .filter(|(_, other)| other.language == embedding.language)
          .flat_map(|(_, other)| other.index.exports(language))
          .collect()
      };

      return Self::complete(
        language,
        &embedding.index,
        &text[..offset - start],
        &others,
        &|_| Vec::new(),
      );
    }

    if let Some(range) = self.import_content(offset) {
      return exports
        .paths(uri)
        .into_iter()
        .map(|path| lsp_types::CompletionItem {
          kind: Some(lsp_types::CompletionItemKind::FILE),
          label: path.clone(),
          text_edit: Some(lsp_types::CompletionTextEdit::Edit(
            lsp_types::TextEdit::new(self.rope.lsp_range(range.clone()), path),
          )),
          ..lsp_types::CompletionItem::default()
        })
        .collect();
    }

    Self::complete(
      language,
      &self.index,
      &self.rope.byte_slice(..offset).to_string(),
      &|| exports.visible(uri),
      &|qualifier| exports.members(uri, qualifier),
    )
  }

  pub(crate) fn definition_of(&self, range: lsp_types::Range) -> Option<usize> {
    self
      .index
      .definitions
      .iter()
      .position(|definition| self.lsp_range(definition.range.clone()) == range)
  }

  pub(crate) fn diagnostics(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<Diagnostic> {
    let mut diagnostics = self
      .parse
      .errors
      .iter()
      .cloned()
      .chain(self.index.diagnostics(language, &self.parse, |reference| {
        exports.resolve(uri, reference).is_some()
      }))
      .chain(exports.diagnostics(language, uri, &self.parse))
      .collect::<Vec<Diagnostic>>();

    let semantics = Semantics::from_index(language, &self.parse, &self.index);

    match uri.to_path() {
      Some(path) => hooks.validate_file(&path, &semantics, &mut diagnostics),
      None => hooks.validate(&semantics, &mut diagnostics),
    }

    diagnostics.extend(self.embeddings.diagnostics(language, hooks));

    diagnostics
      .sort_by_key(|diagnostic| (diagnostic.range.start, diagnostic.range.end));

    diagnostics
  }

  pub(crate) fn document_links(
    &self,
    uri: &lsp_types::Url,
  ) -> Vec<lsp_types::DocumentLink> {
    self
      .index
      .imports
      .iter()
      .filter_map(|import| {
        Some(lsp_types::DocumentLink {
          data: None,
          range: self.rope.lsp_range(import.range.clone()),
          target: Some(uri.join(&import.path).ok()?),
          tooltip: None,
        })
      })
      .collect()
  }

  fn embedded_definition(
    &self,
    offset: usize,
  ) -> Option<EmbeddedDefinition<'_>> {
    let path = self.embeddings.at(offset);

    let (embeddings, run) = *path.last()?;

    let embedding = &embeddings.embeddings[run];

    let start = Embeddings::base(&path) + embedding.range.start;

    let offset = offset - start;

    let (range, (run, definition)) = if let Some((range, definition)) =
      embedding.index.occurrence_at(offset)
    {
      (range, (run, definition))
    } else {
      let reference = embedding.index.reference_at(offset)?;
      (reference.range.clone(), embeddings.resolve(run, reference)?)
    };

    Some(EmbeddedDefinition {
      definition,
      path,
      range: range.start + start..range.end + start,
      run,
    })
  }

  fn embedded_hover(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
    offset: usize,
  ) -> Option<(Range<usize>, String)> {
    let path = self.embeddings.at(offset);

    let (embeddings, run) = *path.last()?;

    let embedding = &embeddings.embeddings[run];

    let language =
      path
        .iter()
        .try_fold(language, |language, (embeddings, run)| {
          language.embedded(&embeddings.embeddings[*run].language)
        })?;

    let start = path
      .iter()
      .map(|(embeddings, run)| embeddings.embeddings[*run].range.start)
      .sum::<usize>();

    let offset = offset - start;

    let hooks = path.iter().try_fold(hooks, |hooks, (embeddings, run)| {
      hooks.embedded(&embeddings.embeddings[*run].language)
    });

    let hover = hooks.and_then(|hooks| {
      let token = embedding
        .parse
        .syntax()
        .token_at_offset(TextSize::try_from(offset).ok()?)
        .right_biased()?;

      Some((
        Range::<usize>::from(token.text_range()),
        hooks.hover(&token)?,
      ))
    });

    if let Some((range, hover)) = hover {
      return Some((range.start + start..range.end + start, hover));
    }

    let (range, kind, name) = if let Some((range, definition)) =
      embedding.index.occurrence_at(offset)
    {
      let definition = &embedding.index.definitions[definition];
      (range, definition.kind, &definition.name)
    } else {
      let reference = embedding.index.reference_at(offset)?;
      let kind = reference
        .builtin
        .or_else(|| embeddings.kind(run, reference))?;
      (reference.range.clone(), kind, &reference.name)
    };

    Some((
      range.start + start..range.end + start,
      format!("{} {name}", language.kinds[kind].name),
    ))
  }

  pub(crate) fn embedded_rename(
    &self,
    language: &Language,
    position: lsp_types::Position,
    name: &str,
  ) -> Option<Result<Vec<lsp_types::TextEdit>, String>> {
    let offset = self.rope.lsp_position_to_byte(position);

    let EmbeddedDefinition {
      definition,
      path,
      run,
      ..
    } = self.embedded_definition(offset)?;

    let (embeddings, _) = *path.last()?;

    let language =
      path
        .iter()
        .try_fold(language, |language, (embeddings, run)| {
          language.embedded(&embeddings.embeddings[*run].language)
        })?;

    let base = Embeddings::base(&path);

    let token = embeddings.embeddings[run].index.definitions[definition].token;

    if !language.lexes_as(name, token) {
      return Some(Err(format!(
        "`{name}` is not a valid `{}`",
        language.name(token),
      )));
    }

    let mut edits = Vec::new();

    for (other, embedding) in embeddings.embeddings.iter().enumerate() {
      let mut ranges = embedding
        .index
        .references
        .iter()
        .filter(|reference| {
          embeddings.resolve(other, reference) == Some((run, definition))
        })
        .map(|reference| reference.range.clone())
        .collect::<Vec<Range<usize>>>();

      if other == run {
        ranges.push(embedding.index.definitions[definition].range.clone());
      }

      ranges.sort_by_key(|range| range.start);

      let local = ranges
        .iter()
        .map(|range| Edit {
          range: range.clone(),
          text: name.into(),
        })
        .collect::<Vec<Edit>>();

      let conflict =
        Semantics::from_index(language, &embedding.parse, &embedding.index)
          .conflicts(&local)
          .into_iter()
          .next();

      if let Some(conflict) = conflict {
        return Some(Err(conflict.message));
      }

      let start = base + embedding.range.start;

      edits.extend(ranges.into_iter().map(|range| {
        lsp_types::TextEdit::new(
          self.lsp_range(range.start + start..range.end + start),
          name.into(),
        )
      }));
    }

    Some(Ok(edits))
  }

  fn extract(
    &self,
    language: &Language,
    range: Range<usize>,
    uri: &lsp_types::Url,
  ) -> Option<lsp_types::CodeActionOrCommand> {
    if range.is_empty() {
      return None;
    }

    let semantics = Semantics::from_index(language, &self.parse, &self.index);

    let (name, edits) = ["value", "Value"]
      .into_iter()
      .find_map(|name| Some((name, semantics.extract(range.clone(), name)?)))?;

    let edits = edits
      .into_iter()
      .map(|edit| {
        lsp_types::TextEdit::new(self.rope.lsp_range(edit.range), edit.text)
      })
      .collect();

    Some(lsp_types::CodeActionOrCommand::CodeAction(
      lsp_types::CodeAction {
        edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
          uri.clone(),
          edits,
        )]))),
        kind: Some(lsp_types::CodeActionKind::REFACTOR_EXTRACT),
        title: format!("Extract into `{name}`"),
        ..lsp_types::CodeAction::default()
      },
    ))
  }

  pub(crate) fn folding_ranges(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::FoldingRange> {
    let mut ranges = self
      .parse
      .syntax()
      .descendants()
      .filter(|node| {
        language.scope(node.kind())
          || node
            .first_child_or_token()
            .and_then(NodeOrToken::into_token)
            .is_some_and(|token| matches!(token.text(), "(" | "[" | "{"))
      })
      .map(|node| self.lines(node.text_range().into()))
      .filter(|(start, end)| start < end)
      .collect::<BTreeSet<(u32, u32)>>()
      .into_iter()
      .map(|(start_line, end_line)| lsp_types::FoldingRange {
        end_line,
        start_line,
        ..lsp_types::FoldingRange::default()
      })
      .chain(self.comment_folding_ranges(language))
      .collect::<Vec<lsp_types::FoldingRange>>();

    ranges.sort_by_key(|range| (range.start_line, range.end_line));

    ranges
  }

  pub(crate) fn formatting(
    &self,
    language: &Language,
  ) -> Option<Vec<lsp_types::TextEdit>> {
    let text = self.rope.to_string();

    let formatted = format(language, &text).ok()?;

    Some(if formatted == text {
      Vec::new()
    } else {
      vec![lsp_types::TextEdit {
        new_text: formatted,
        range: self.rope.lsp_range(0..text.len()),
      }]
    })
  }

  pub(crate) fn highlights(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<Highlight> {
    let mut spans = Vec::new();

    Self::spans(
      language,
      &self.parse,
      &self.index,
      &self.embeddings,
      &|reference| exports.resolve(uri, reference).map(|symbol| symbol.kind),
      0,
      &mut spans,
    );

    spans
      .into_iter()
      .map(|(range, name, _)| Highlight {
        name: name.into(),
        range,
      })
      .collect()
  }

  fn hook_hover(
    &self,
    hooks: &dyn Hooks,
    offset: usize,
  ) -> Option<(Range<usize>, String)> {
    let offset = TextSize::try_from(offset).ok()?;

    let token = self.parse.syntax().token_at_offset(offset).right_biased()?;

    let hover = hooks.hover(&token)?;

    Some((token.text_range().into(), hover))
  }

  pub(crate) fn hover(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Option<lsp_types::Hover> {
    let offset = self.rope.lsp_position_to_byte(position);

    let (range, value) = if let Some(hover) =
      self.embedded_hover(language, hooks, offset)
    {
      hover
    } else if let Some(hover) = self.hook_hover(hooks, offset) {
      hover
    } else if let Some((range, definition)) = self.index.occurrence_at(offset) {
      let definition = &self.index.definitions[definition];

      (
        range,
        format!("{} {}", definition.kind(language).name, definition.name),
      )
    } else {
      let reference = self.index.reference_at(offset)?;

      let export = exports.resolve(uri, reference)?;

      (
        reference.range.clone(),
        format!("{} {}", language.kinds[export.kind].name, reference.name),
      )
    };

    Some(lsp_types::Hover {
      contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
        kind: lsp_types::MarkupKind::PlainText,
        value,
      }),
      range: Some(self.rope.lsp_range(range)),
    })
  }

  fn import_actions(
    &self,
    language: &Language,
    diagnostic: &Diagnostic,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::CodeActionOrCommand> {
    if diagnostic.code != Some("undefined_name") {
      return Vec::new();
    }

    let Some(reference) = self.index.reference_at(diagnostic.range.start)
    else {
      return Vec::new();
    };

    let targets = exports.importable(uri, reference);

    let lsp = diagnostic.lsp(&self.rope, uri, exports);

    targets
      .iter()
      .filter_map(|target| {
        let path = uri.make_relative(target)?;

        let edit = self.import_edit(language, &path, exports)?;

        let fix = Fix {
          edits: vec![edit],
          title: format!("Import `{}` from `{path}`", reference.name),
        };

        Some(lsp_types::CodeActionOrCommand::CodeAction(code_action(
          &fix,
          &self.rope,
          uri,
          lsp.clone(),
          targets.len() == 1,
        )))
      })
      .collect()
  }

  fn import_content(&self, offset: usize) -> Option<Range<usize>> {
    self.index.imports.iter().find_map(|import| {
      let range = import.content();
      (range.start <= offset && offset <= range.end).then_some(range)
    })
  }

  fn import_edit(
    &self,
    language: &Language,
    path: &str,
    exports: Exports,
  ) -> Option<Edit> {
    let (template, content) = self
      .import_template(language)
      .or_else(|| exports.import_template(language))
      .or_else(|| Import::sampled(language))?;

    let text = format!(
      "{}{path}{}",
      &template[..content.start],
      &template[content.end..],
    );

    let edit = match self.index.imports.last() {
      Some(last) => {
        let end = last.extent(language, &self.parse)?.end;

        Edit {
          range: end..end,
          text: format!("\n{text}"),
        }
      }
      None => Edit {
        range: 0..0,
        text: format!("{text}\n"),
      },
    };

    let mut source = self.text();

    source.replace_range(edit.range.clone(), &edit.text);

    let parse = language.parse(&source);

    let valid = parse.errors.len() <= self.parse.errors.len()
      && Index::new(language, &parse).imports.len()
        == self.index.imports.len() + 1;

    valid.then_some(edit)
  }

  pub(crate) fn import_template(
    &self,
    language: &Language,
  ) -> Option<(String, Range<usize>)> {
    self
      .index
      .imports
      .first()?
      .template(language, &self.parse, &self.text())
  }

  pub(crate) fn incoming_calls(
    &self,
    language: &Language,
    target: &lsp_types::Location,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::CallHierarchyIncomingCall> {
    let mut calls = BTreeMap::<usize, Vec<lsp_types::Range>>::new();

    for reference in &self.index.references {
      if !self.refers(reference, target, uri, exports) {
        continue;
      }

      let Some(caller) = self.caller(&reference.range) else {
        continue;
      };

      calls
        .entry(caller)
        .or_default()
        .push(self.lsp_range(reference.range.clone()));
    }

    calls
      .into_iter()
      .map(
        |(caller, from_ranges)| lsp_types::CallHierarchyIncomingCall {
          from: self.call_item(language, caller, uri),
          from_ranges,
        },
      )
      .collect()
  }

  pub(crate) fn index(&self) -> &Index {
    &self.index
  }

  fn inline(
    &self,
    language: &Language,
    offset: usize,
    uri: &lsp_types::Url,
  ) -> Option<lsp_types::CodeActionOrCommand> {
    let token = self
      .parse
      .syntax()
      .token_at_offset(TextSize::try_from(offset).ok()?)
      .right_biased()?;

    let edits = Semantics::from_index(language, &self.parse, &self.index)
      .inline(&token)?
      .into_iter()
      .map(|edit| {
        lsp_types::TextEdit::new(self.rope.lsp_range(edit.range), edit.text)
      })
      .collect();

    Some(lsp_types::CodeActionOrCommand::CodeAction(
      lsp_types::CodeAction {
        edit: Some(lsp_types::WorkspaceEdit::new(HashMap::from([(
          uri.clone(),
          edits,
        )]))),
        kind: Some(lsp_types::CodeActionKind::REFACTOR_INLINE),
        title: format!("Inline `{}`", token.text()),
        ..lsp_types::CodeAction::default()
      },
    ))
  }

  fn lines(&self, range: Range<usize>) -> (u32, u32) {
    let line =
      |byte| u32::try_from(self.rope.byte_to_line(byte)).unwrap_or(u32::MAX);

    (line(range.start), line(range.end))
  }

  pub(crate) fn location(
    &self,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Option<lsp_types::Location> {
    let offset = self.rope.lsp_position_to_byte(position);

    if let Some(EmbeddedDefinition {
      definition,
      path,
      run,
      ..
    }) = self.embedded_definition(offset)
    {
      let (embeddings, _) = path.last()?;

      return Some(lsp_types::Location::new(
        uri.clone(),
        self.lsp_range(embeddings.definition_range(
          run,
          definition,
          Embeddings::base(&path),
        )),
      ));
    }

    self
      .symbol(position, uri, exports)
      .map(|symbol| symbol.location)
  }

  pub(crate) fn lsp_diagnostics(
    &self,
    diagnostics: &[Diagnostic],
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::Diagnostic> {
    diagnostics
      .iter()
      .map(|diagnostic| diagnostic.lsp(&self.rope, uri, exports))
      .collect()
  }

  pub(crate) fn lsp_range(&self, range: Range<usize>) -> lsp_types::Range {
    self.rope.lsp_range(range)
  }

  fn member(parse: &Parse) -> bool {
    parse
      .completion_bindings
      .iter()
      .any(|binding| matches!(binding, Binding::Reference { member: true, .. }))
  }

  fn names<'a>(
    index: &'a Index,
    language: &Language,
    parse: &Parse,
    offset: usize,
    visible: &dyn Fn() -> Vec<&'a DefinitionData>,
    members: &dyn Fn(usize) -> Vec<&'a DefinitionData>,
  ) -> Vec<&'a DefinitionData> {
    let field =
      parse
        .completion_bindings
        .iter()
        .find_map(|binding| match binding {
          Binding::Reference {
            field: Some(field), ..
          } => Some(field.as_str()),
          _ => None,
        });

    if field.is_none() && !Self::member(parse) {
      let mut names = index.visible(language, offset);
      names.extend(visible());
      return names;
    }

    let Some(last) =
      iter::successors(parse.syntax().last_token(), SyntaxToken::prev_token)
        .find(|token| !language.trivia(token.kind()))
    else {
      return Vec::new();
    };

    let qualifier = match field {
      Some(field) => Indexer::anchor(parse, &last, field)
        .and_then(|range| index.first_reference(&range)),
      None => {
        Indexer::qualifier(language, Some(last.into())).and_then(|qualifier| {
          index.reference_starting_at(qualifier.text_range().start().into())
        })
      }
    };

    let Some(qualifier) = qualifier else {
      return Vec::new();
    };

    let found = index.visible_members(language, qualifier, offset);

    if found.is_empty() {
      return members(qualifier);
    }

    found
  }

  pub(crate) fn new(language: &Language, text: &str) -> Self {
    let parse = language.parse(text);

    Self {
      embeddings: Embeddings::new(
        language,
        &parse,
        text,
        &Embeddings::default(),
      ),
      index: Index::new(language, &parse),
      parse,
      rope: Rope::from_str(text),
    }
  }

  pub(crate) fn outgoing_calls(
    &self,
    definition: usize,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<(lsp_types::Location, lsp_types::Range)> {
    let node = &self.index.definitions[definition].node;

    self
      .index
      .references
      .iter()
      .filter(|reference| within(&reference.range, node))
      .filter(|reference| {
        reference.resolved.is_none_or(|target| {
          target == definition
            || !within(&self.index.definitions[target].range, node)
        })
      })
      .filter_map(|reference| {
        Some((
          self.resolve(reference, uri, exports)?.location,
          self.lsp_range(reference.range.clone()),
        ))
      })
      .collect()
  }

  pub(crate) fn prepare_rename(
    &self,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Option<lsp_types::Range> {
    let offset = self.rope.lsp_position_to_byte(position);

    if let Some(definition) = self.embedded_definition(offset) {
      return Some(self.rope.lsp_range(definition.range));
    }

    if let Some((range, _)) = self.index.occurrence_at(offset) {
      return Some(self.rope.lsp_range(range));
    }

    let reference = self.index.reference_at(offset)?;

    exports.resolve(uri, reference)?;

    Some(self.rope.lsp_range(reference.range.clone()))
  }

  pub(crate) fn range_formatting(
    &self,
    language: &Language,
    range: lsp_types::Range,
  ) -> Option<Vec<lsp_types::TextEdit>> {
    let text = self.rope.to_string();

    let formatted = format(language, &text).ok()?;

    let start = self.rope.lsp_position_to_byte(range.start);

    let end = self.rope.lsp_position_to_byte(range.end);

    Some(
      whitespace_edits(&text, &formatted)?
        .into_iter()
        .filter(|(range, _)| range.start <= end && start <= range.end)
        .map(|(range, text)| {
          lsp_types::TextEdit::new(self.rope.lsp_range(range), text.into())
        })
        .collect(),
    )
  }

  pub(crate) fn references(
    &self,
    target: &lsp_types::Location,
    name: Option<&str>,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Vec<lsp_types::Location> {
    self
      .index
      .references
      .iter()
      .filter(|reference| {
        name.is_none_or(|name| reference.name == name)
          && self.refers(reference, target, uri, exports)
      })
      .map(|reference| {
        lsp_types::Location::new(
          uri.clone(),
          self.lsp_range(reference.range.clone()),
        )
      })
      .chain(self.embeddings.flatten(0).into_iter().flat_map(
        |(embeddings, run, base)| {
          let embedding = &embeddings.embeddings[run];

          let start = base + embedding.range.start;

          embedding
            .index
            .references
            .iter()
            .filter_map(move |reference| {
              let (other, definition) = embeddings.resolve(run, reference)?;

              let location = lsp_types::Location::new(
                uri.clone(),
                self.lsp_range(
                  embeddings.definition_range(other, definition, base),
                ),
              );

              (location == *target).then(|| {
                lsp_types::Location::new(
                  uri.clone(),
                  self.lsp_range(
                    reference.range.start + start..reference.range.end + start,
                  ),
                )
              })
            })
        },
      ))
      .collect()
  }

  fn refers(
    &self,
    reference: &Reference,
    target: &lsp_types::Location,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> bool {
    match reference.resolved {
      Some(definition) => {
        *uri == target.uri
          && self.lsp_range(self.index.definitions[definition].range.clone())
            == target.range
      }
      None => exports
        .resolve(uri, reference)
        .is_some_and(|symbol| symbol.location == *target),
    }
  }

  fn relocations(
    &self,
    language: &Language,
    offset: usize,
    uri: &lsp_types::Url,
    exports: Exports,
    creates: bool,
  ) -> Vec<lsp_types::CodeActionOrCommand> {
    let Some((definition, data)) =
      self.index.definitions.iter().enumerate().find(|(_, data)| {
        data.scope == 0
          && data.range.start <= offset
          && offset <= data.range.end
      })
    else {
      return Vec::new();
    };

    let file = Path::new(uri.path())
      .extension()
      .and_then(|extension| extension.to_str())
      .and_then(|extension| {
        uri.join(&format!("{}.{extension}", data.name)).ok()
      })
      .filter(|_| creates);

    let mut targets = exports
      .neighbors(language, uri)
      .into_iter()
      .cloned()
      .collect::<Vec<lsp_types::Url>>();

    targets.extend(file.filter(|file| !targets.contains(file)));

    targets
      .iter()
      .filter_map(|target| {
        let edit = exports.relocate(language, uri, definition, target)?;

        let path = uri.make_relative(target)?;

        Some(lsp_types::CodeActionOrCommand::CodeAction(
          lsp_types::CodeAction {
            edit: Some(edit),
            kind: Some(lsp_types::CodeActionKind::new("refactor.move")),
            title: format!("Move `{}` to `{path}`", data.name),
            ..lsp_types::CodeAction::default()
          },
        ))
      })
      .collect()
  }

  pub(crate) fn rename_conflict(
    &self,
    language: &Language,
    edits: &[lsp_types::TextEdit],
  ) -> Option<String> {
    let mut edits = edits
      .iter()
      .map(|edit| Edit {
        range: self.rope.lsp_position_to_byte(edit.range.start)
          ..self.rope.lsp_position_to_byte(edit.range.end),
        text: edit.new_text.clone(),
      })
      .collect::<Vec<Edit>>();

    edits.sort_by_key(|edit| edit.range.start);

    Semantics::from_index(language, &self.parse, &self.index)
      .conflicts(&edits)
      .into_iter()
      .next()
      .map(|diagnostic| diagnostic.message)
  }

  fn resolve(
    &self,
    reference: &Reference,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Option<Symbol> {
    match reference.resolved {
      Some(definition) => {
        Some(self.symbol_of(&self.index.definitions[definition], uri))
      }
      None => exports.resolve(uri, reference),
    }
  }

  pub(crate) fn selection_range(
    &self,
    position: lsp_types::Position,
  ) -> Option<lsp_types::SelectionRange> {
    let offset =
      TextSize::try_from(self.rope.lsp_position_to_byte(position)).ok()?;

    let token = self.parse.syntax().token_at_offset(offset).right_biased()?;

    let mut ranges = vec![token.text_range()];

    for node in token.parent_ancestors() {
      if ranges.last() != Some(&node.text_range()) {
        ranges.push(node.text_range());
      }
    }

    ranges.into_iter().rev().fold(None, |parent, range| {
      Some(lsp_types::SelectionRange {
        parent: parent.map(Box::new),
        range: self.rope.lsp_range(range.into()),
      })
    })
  }

  pub(crate) fn semantic_tokens(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    exports: Exports,
    range: Option<lsp_types::Range>,
  ) -> Vec<lsp_types::SemanticToken> {
    let legend = language
      .legend()
      .into_iter()
      .zip(0..)
      .collect::<FxHashMap<&str, u32>>();

    let text = self.rope.to_string();

    let mut spans = Vec::new();

    Self::spans(
      language,
      &self.parse,
      &self.index,
      &self.embeddings,
      &|reference| exports.resolve(uri, reference).map(|symbol| symbol.kind),
      0,
      &mut spans,
    );

    let mut tokens = Vec::new();

    let mut previous = lsp_types::Position::new(0, 0);

    let mut cursor = Cursor::default();

    let mut consumed = 0;

    for (span, name, modifiers) in spans {
      cursor.lines(&text[consumed..span.start], |_, _| {});

      consumed = span.end;

      let Some(&highlight) = legend.get(name) else {
        cursor.lines(&text[span], |_, _| {});
        continue;
      };

      cursor.lines(&text[span], |position, text| {
        let text = text.trim_end_matches(['\r', '\n']);

        if text.is_empty() {
          return;
        }

        if range
          .is_some_and(|range| position < range.start || position >= range.end)
        {
          return;
        }

        tokens.push(lsp_types::SemanticToken {
          delta_line: position.line - previous.line,
          delta_start: if position.line == previous.line {
            position.character - previous.character
          } else {
            position.character
          },
          length: u32::try_from(text.encode_utf16().count())
            .unwrap_or(u32::MAX),
          token_modifiers_bitset: modifiers,
          token_type: highlight,
        });

        previous = position;
      });
    }

    tokens
  }

  fn spans<'a>(
    language: &'a Language,
    parse: &Parse,
    index: &Index,
    embeddings: &Embeddings,
    external: &dyn Fn(&Reference) -> Option<usize>,
    offset: usize,
    spans: &mut Vec<(Range<usize>, &'a str, u32)>,
  ) {
    let mut names = index
      .kinds(external)
      .into_iter()
      .collect::<Vec<(usize, (usize, bool))>>();

    names.sort_unstable_by_key(|(start, _)| *start);

    let mut names = names.into_iter().peekable();

    let kinds = language
      .kinds
      .iter()
      .map(|kind| {
        language
          .highlights
          .index(&kind.name)
          .map(|_| kind.name.as_str())
      })
      .collect::<Vec<Option<&str>>>();

    let mut pending = embeddings.embeddings.iter().enumerate().peekable();

    for (kind, token, start) in parse.tokens() {
      let range = start..start + token.len();

      while let Some((run, embedding)) =
        pending.next_if(|(_, embedding)| embedding.range.start <= range.start)
      {
        let Some(embedded) = language.embedded(&embedding.language) else {
          continue;
        };

        Self::spans(
          embedded,
          &embedding.parse,
          &embedding.index,
          &embedding.embeddings,
          &|reference| embeddings.kind(run, reference),
          offset + embedding.range.start,
          spans,
        );
      }

      if embeddings.embeddings.iter().any(|embedding| {
        embedding.range.start <= range.start && range.end <= embedding.range.end
      }) {
        continue;
      }

      while names.next_if(|(start, _)| *start < range.start).is_some() {}

      let highlight = match names.next_if(|(start, _)| *start == range.start) {
        Some((_, (kind, declaration))) => {
          kinds[kind].map(|name| (name, u32::from(declaration)))
        }
        None => language.highlights.name(kind).map(|name| (name, 0)),
      };

      if let Some((name, modifiers)) = highlight {
        spans.push((offset + range.start..offset + range.end, name, modifiers));
      }
    }
  }

  pub(crate) fn symbol(
    &self,
    position: lsp_types::Position,
    uri: &lsp_types::Url,
    exports: Exports,
  ) -> Option<Symbol> {
    let offset = self.rope.lsp_position_to_byte(position);

    if let Some(definition) = self.index.definition_at(offset) {
      return Some(self.symbol_of(&self.index.definitions[definition], uri));
    }

    self.resolve(self.index.reference_at(offset)?, uri, exports)
  }

  pub(crate) fn symbol_of(
    &self,
    definition: &DefinitionData,
    uri: &lsp_types::Url,
  ) -> Symbol {
    Symbol {
      kind: definition.kind,
      location: lsp_types::Location::new(
        uri.clone(),
        self.lsp_range(definition.range.clone()),
      ),
      token: definition.token,
    }
  }

  pub(crate) fn symbols(
    &self,
    language: &Language,
  ) -> Vec<lsp_types::DocumentSymbol> {
    Outline::new(language, self).symbols(0)
  }

  pub(crate) fn text(&self) -> String {
    self.rope.to_string()
  }

  pub(crate) fn text_in(&self, range: lsp_types::Range) -> String {
    let start = self.rope.lsp_position_to_byte(range.start);

    let end = self.rope.lsp_position_to_byte(range.end);

    self.rope.byte_slice(start..end.max(start)).to_string()
  }

  pub(crate) fn workspace_symbols(
    &self,
    language: &Language,
    uri: &lsp_types::Url,
    query: &str,
  ) -> Vec<lsp_types::WorkspaceSymbol> {
    self
      .index
      .items()
      .filter(|(definition, _)| matches(&definition.name, query))
      .map(|(definition, owner)| lsp_types::WorkspaceSymbol {
        container_name: owner.map(|owner| owner.name.clone()),
        data: None,
        kind: symbol_kind(definition.kind(language)),
        location: lsp_types::OneOf::Left(
          self.symbol_of(definition, uri).location,
        ),
        name: definition.name.clone(),
        tags: None,
      })
      .collect()
  }
}

impl AsRef<Parse> for Document {
  fn as_ref(&self) -> &Parse {
    &self.parse
  }
}

impl AsRef<Index> for Document {
  fn as_ref(&self) -> &Index {
    &self.index
  }
}

fn matches(name: &str, query: &str) -> bool {
  let mut characters = name.chars().flat_map(char::to_lowercase);

  query
    .chars()
    .flat_map(char::to_lowercase)
    .all(|query| characters.any(|character| character == query))
}

fn whitespace_edits<'a>(
  old: &str,
  new: &'a str,
) -> Option<Vec<(Range<usize>, &'a str)>> {
  let mut edits = Vec::new();

  let mut old_index = 0;

  let mut new_index = 0;

  loop {
    let old_end = whitespace_end(old, old_index);

    let new_end = whitespace_end(new, new_index);

    if old[old_index..old_end] != new[new_index..new_end] {
      edits.push((old_index..old_end, &new[new_index..new_end]));
    }

    let old_character = old[old_end..].chars().next();

    let new_character = new[new_end..].chars().next();

    if old_character != new_character {
      return None;
    }

    let Some(character) = old_character else {
      return Some(edits);
    };

    old_index = old_end + character.len_utf8();

    new_index = new_end + character.len_utf8();
  }
}

fn whitespace_end(text: &str, start: usize) -> usize {
  text[start..]
    .find(|character: char| !character.is_whitespace())
    .map_or(text.len(), |offset| start + offset)
}

fn within(inner: &Range<usize>, outer: &Range<usize>) -> bool {
  outer.start <= inner.start && inner.end <= outer.end
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn matches() {
    #[track_caller]
    fn case(name: &str, query: &str, expected: bool) {
      assert_eq!(super::matches(name, query), expected);
    }

    case("foo", "", true);
    case("foo", "fo", true);
    case("fooBar", "fb", true);
    case("foo", "FO", true);
    case("foo", "of", false);
    case("foo", "fooo", false);
  }

  #[test]
  fn whitespace_edits() {
    #[track_caller]
    fn case(old: &str, new: &str, expected: Option<&[(Range<usize>, &str)]>) {
      assert_eq!(
        super::whitespace_edits(old, new),
        expected.map(<[(Range<usize>, &str)]>::to_vec),
      );
    }

    case("foo  bar", "foo bar", Some(&[(3..5, " ")]));
    case("foo", "foo", Some(&[]));
    case(" foo\n", "foo", Some(&[(0..1, ""), (4..5, "")]));
    case("foo", "bar", None);
    case("foo", "foo;", None);
  }

  #[test]
  fn change() {
    let language = r"
      grammar foo;
      token bar = /[a-z]+/;
      trivia space = /\s+/;
      Baz = bar*;
    "
    .parse::<Language>()
    .unwrap();

    let mut document = Document::new(&language, "foo");

    document.change(
      &language,
      vec![
        lsp_types::TextDocumentContentChangeEvent {
          range: Some(lsp_types::Range::new(
            lsp_types::Position::new(0, 0),
            lsp_types::Position::new(0, 0),
          )),
          range_length: None,
          text: "bar ".into(),
        },
        lsp_types::TextDocumentContentChangeEvent {
          range: Some(lsp_types::Range::new(
            lsp_types::Position::new(0, 0),
            lsp_types::Position::new(0, 3),
          )),
          range_length: None,
          text: "baz".into(),
        },
      ],
    );

    assert_eq!(document.parse, language.parse("baz foo"));
  }
}
