use super::*;

#[derive(Clone, Debug, Default)]
pub(crate) struct Embeddings {
  pub(crate) embeddings: Vec<Embedding>,
  projects: BTreeMap<String, Project<usize, Arc<Index>>>,
}

impl Embeddings {
  pub(crate) fn at(&self, offset: usize) -> Vec<(&Self, usize)> {
    let Some(run) = self.embeddings.iter().position(|embedding| {
      embedding.range.start <= offset && offset <= embedding.range.end
    }) else {
      return Vec::new();
    };

    let embedding = &self.embeddings[run];

    iter::once((self, run))
      .chain(embedding.embeddings.at(offset - embedding.range.start))
      .collect()
  }

  pub(crate) fn base(path: &[(&Self, usize)]) -> usize {
    path
      .iter()
      .rev()
      .skip(1)
      .map(|(embeddings, run)| embeddings.embeddings[*run].range.start)
      .sum()
  }

  pub(crate) fn definition_range(
    &self,
    run: usize,
    definition: usize,
    base: usize,
  ) -> Range<usize> {
    let embedding = &self.embeddings[run];

    let range = &embedding.index.definitions[definition].range;

    let start = base + embedding.range.start;

    range.start + start..range.end + start
  }

  pub(crate) fn diagnostics(
    &self,
    language: &Language,
    hooks: &dyn Hooks,
  ) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for (run, embedding) in self.embeddings.iter().enumerate() {
      let Some(embedded) = language.embedded(&embedding.language) else {
        continue;
      };

      let mut local = embedding
        .parse
        .errors
        .iter()
        .cloned()
        .chain(embedding.index.diagnostics(
          embedded,
          &embedding.parse,
          |reference| self.resolve(run, reference).is_some(),
        ))
        .collect::<Vec<Diagnostic>>();

      let hooks = hooks.embedded(&embedding.language).unwrap_or(&());

      hooks.validate(
        &Semantics::from_index(embedded, &embedding.parse, &embedding.index),
        &mut local,
      );

      local.extend(embedding.embeddings.diagnostics(embedded, hooks));

      diagnostics.extend(
        local
          .into_iter()
          .map(|diagnostic| embedding.shift(diagnostic)),
      );
    }

    diagnostics
  }

  pub(crate) fn flatten(&self, base: usize) -> Vec<(&Self, usize, usize)> {
    self
      .embeddings
      .iter()
      .enumerate()
      .flat_map(|(run, embedding)| {
        iter::once((self, run, base))
          .chain(embedding.embeddings.flatten(base + embedding.range.start))
      })
      .collect()
  }

  pub(crate) fn kind(
    &self,
    run: usize,
    reference: &Reference,
  ) -> Option<usize> {
    let (run, definition) = self.resolve(run, reference)?;

    Some(self.embeddings[run].index.definitions[definition].kind)
  }

  pub(crate) fn new(
    language: &Language,
    parse: &Parse,
    text: &str,
    previous: &Self,
  ) -> Self {
    let embeddings = language
      .injections(parse)
      .into_iter()
      .filter(|injection| !injection.range.is_empty())
      .filter_map(|injection| {
        let embedded = language.embedded(&injection.language)?;

        let text = &text[injection.range.clone()];

        let reused = previous.embeddings.iter().find(|embedding| {
          embedding.language == injection.language
            && embedding.parse.syntax().text() == text
        });

        if let Some(embedding) = reused {
          return Some(Embedding {
            range: injection.range,
            ..embedding.clone()
          });
        }

        let parse = embedded.parse(text);

        Some(Embedding {
          embeddings: Self::new(embedded, &parse, text, &Self::default()),
          index: Arc::new(Index::new(embedded, &parse)),
          language: injection.language,
          parse,
          range: injection.range,
        })
      })
      .collect::<Vec<Embedding>>();

    let mut projects = BTreeMap::<String, Project<usize, Arc<Index>>>::new();

    for (run, embedding) in embeddings.iter().enumerate() {
      let Some(embedded) = language.embedded(&embedding.language) else {
        continue;
      };

      projects
        .entry(embedding.language.clone())
        .or_insert_with(|| Project::new(embedded, |_, _| None))
        .insert(embedded, run, embedding.index.clone());
    }

    Self {
      embeddings,
      projects,
    }
  }

  pub(crate) fn resolve(
    &self,
    run: usize,
    reference: &Reference,
  ) -> Option<(usize, usize)> {
    if let Some(definition) = reference.resolved {
      return Some((run, definition));
    }

    let project = self.projects.get(&self.embeddings[run].language)?;

    let (file, definition) = project.resolve(project.id(&run)?, reference)?;

    Some((*project.path(file)?, definition))
  }
}
