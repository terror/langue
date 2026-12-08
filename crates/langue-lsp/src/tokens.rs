use super::*;

#[derive(Debug, Default)]
pub(crate) struct Tokens {
  next: AtomicU64,
  results:
    Mutex<HashMap<lsp_types::Url, (String, Vec<lsp_types::SemanticToken>)>>,
}

impl Tokens {
  pub(crate) fn delta(
    &self,
    uri: &lsp_types::Url,
    previous: &str,
    data: Vec<lsp_types::SemanticToken>,
  ) -> lsp_types::SemanticTokensFullDeltaResult {
    let old = self
      .results()
      .get(uri)
      .filter(|(id, _)| id == previous)
      .map(|(_, data)| data.clone());

    let Some(old) = old else {
      return lsp_types::SemanticTokensFullDeltaResult::Tokens(
        self.full(uri, data),
      );
    };

    let edits = edits(&old, &data);

    lsp_types::SemanticTokensFullDeltaResult::TokensDelta(
      lsp_types::SemanticTokensDelta {
        edits,
        result_id: Some(self.store(uri, data)),
      },
    )
  }

  pub(crate) fn full(
    &self,
    uri: &lsp_types::Url,
    data: Vec<lsp_types::SemanticToken>,
  ) -> lsp_types::SemanticTokens {
    lsp_types::SemanticTokens {
      result_id: Some(self.store(uri, data.clone())),
      data,
    }
  }

  pub(crate) fn remove(&self, uri: &lsp_types::Url) {
    self.results().remove(uri);
  }

  fn results(
    &self,
  ) -> MutexGuard<
    '_,
    HashMap<lsp_types::Url, (String, Vec<lsp_types::SemanticToken>)>,
  > {
    self.results.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn store(
    &self,
    uri: &lsp_types::Url,
    data: Vec<lsp_types::SemanticToken>,
  ) -> String {
    let id =
      (self.next.fetch_add(1, atomic::Ordering::Relaxed) + 1).to_string();

    self.results().insert(uri.clone(), (id.clone(), data));

    id
  }
}

fn edits(
  old: &[lsp_types::SemanticToken],
  new: &[lsp_types::SemanticToken],
) -> Vec<lsp_types::SemanticTokensEdit> {
  let prefix = old
    .iter()
    .zip(new)
    .take_while(|(old, new)| old == new)
    .count();

  let suffix = old[prefix..]
    .iter()
    .rev()
    .zip(new[prefix..].iter().rev())
    .take_while(|(old, new)| old == new)
    .count();

  if prefix == old.len() && prefix == new.len() {
    return Vec::new();
  }

  let integers = |tokens: usize| u32::try_from(tokens * 5).unwrap_or(u32::MAX);

  vec![lsp_types::SemanticTokensEdit {
    data: Some(new[prefix..new.len() - suffix].to_vec()),
    delete_count: integers(old.len() - prefix - suffix),
    start: integers(prefix),
  }]
}

#[cfg(test)]
mod tests {
  use pretty_assertions::assert_eq;

  #[test]
  fn edits() {
    #[track_caller]
    fn case(old: &[u32], new: &[u32], expected: Option<(u32, u32, &[u32])>) {
      let tokens = |lengths: &[u32]| {
        lengths
          .iter()
          .map(|&length| lsp_types::SemanticToken {
            length,
            ..lsp_types::SemanticToken::default()
          })
          .collect::<Vec<lsp_types::SemanticToken>>()
      };

      assert_eq!(
        super::edits(&tokens(old), &tokens(new)),
        expected
          .map(
            |(start, delete_count, data)| lsp_types::SemanticTokensEdit {
              data: Some(tokens(data)),
              delete_count,
              start,
            }
          )
          .into_iter()
          .collect::<Vec<lsp_types::SemanticTokensEdit>>(),
      );
    }

    case(&[1, 2], &[1, 2], None);
    case(&[1, 2, 3], &[1, 4, 3], Some((5, 5, &[4])));
    case(&[1, 2], &[1, 2, 3], Some((10, 0, &[3])));
    case(&[1, 2, 3], &[1, 3], Some((5, 5, &[])));
    case(&[1, 1], &[1], Some((5, 5, &[])));
    case(&[], &[1], Some((0, 0, &[1])));
  }
}
