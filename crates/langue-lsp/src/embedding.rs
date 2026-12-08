use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Embedding {
  pub(crate) embeddings: Vec<Embedding>,
  pub(crate) index: Index,
  pub(crate) language: String,
  pub(crate) parse: Parse,
  pub(crate) range: Range<usize>,
}

impl Embedding {
  pub(crate) fn all(
    language: &Language,
    parse: &Parse,
    text: &str,
    previous: &[Self],
  ) -> Vec<Self> {
    language
      .injections(parse)
      .into_iter()
      .filter(|injection| !injection.range.is_empty())
      .filter_map(|injection| {
        let embedded = language.embedded(&injection.language)?;

        let text = &text[injection.range.clone()];

        let reused = previous.iter().find(|embedding| {
          embedding.language == injection.language
            && embedding.parse.syntax().text() == text
        });

        if let Some(embedding) = reused {
          return Some(Self {
            range: injection.range,
            ..embedding.clone()
          });
        }

        let parse = embedded.parse(text);

        Some(Self {
          embeddings: Self::all(embedded, &parse, text, &[]),
          index: Index::new(embedded, &parse),
          language: injection.language,
          parse,
          range: injection.range,
        })
      })
      .collect()
  }

  pub(crate) fn diagnostics(&self, language: &Language) -> Vec<Diagnostic> {
    let Some(embedded) = language.embedded(&self.language) else {
      return Vec::new();
    };

    self
      .parse
      .errors
      .iter()
      .cloned()
      .chain(self.index.diagnostics(embedded, &self.parse, |_| false))
      .chain(
        self
          .embeddings
          .iter()
          .flat_map(|embedding| embedding.diagnostics(embedded)),
      )
      .map(|diagnostic| self.shift(diagnostic))
      .collect()
  }

  pub(crate) fn flatten(
    embeddings: &[Self],
    start: usize,
  ) -> Vec<(&Self, usize)> {
    embeddings
      .iter()
      .flat_map(|embedding| {
        let start = start + embedding.range.start;
        iter::once((embedding, start))
          .chain(Self::flatten(&embedding.embeddings, start))
      })
      .collect()
  }

  pub(crate) fn path(embeddings: &[Self], offset: usize) -> Vec<&Self> {
    let Some(embedding) = embeddings.iter().find(|embedding| {
      embedding.range.start <= offset && offset <= embedding.range.end
    }) else {
      return Vec::new();
    };

    iter::once(embedding)
      .chain(Self::path(
        &embedding.embeddings,
        offset - embedding.range.start,
      ))
      .collect()
  }

  fn shift(&self, diagnostic: Diagnostic) -> Diagnostic {
    let shift = |range: Range<usize>| {
      range.start + self.range.start..range.end + self.range.start
    };

    Diagnostic {
      fixes: diagnostic
        .fixes
        .into_iter()
        .map(|fix| Fix {
          edits: fix
            .edits
            .into_iter()
            .map(|edit| Edit {
              range: shift(edit.range),
              text: edit.text,
            })
            .collect(),
          title: fix.title,
        })
        .collect(),
      labels: diagnostic
        .labels
        .into_iter()
        .map(|label| match label.file {
          Some(_) => label,
          None => Label {
            range: shift(label.range.clone()),
            ..label
          },
        })
        .collect(),
      range: shift(diagnostic.range),
      ..diagnostic
    }
  }
}
