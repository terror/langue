use super::*;

#[derive(Debug)]
pub(crate) struct BundleLanguage {
  pub(crate) name: String,
  pub(crate) path: PathBuf,
  pub(crate) range: Range<usize>,
  pub(crate) text: String,
}

impl BundleLanguage {
  pub(crate) fn load(
    &self,
    loading: &mut Vec<PathBuf>,
    loader: &Loader,
  ) -> Result<Option<Language>, String> {
    let canonical = loader
      .canonicalize(&self.path)
      .map_err(|error| error.to_string())?;

    if loading.contains(&canonical) {
      return Ok(None);
    }

    let bundle = Bundle::open(&self.path, loader.clone())
      .map_err(|error| error.to_string())?;

    if !bundle.diagnostics().is_empty() {
      return Err("grammar has errors".into());
    }

    let mut language = bundle
      .text()
      .parse::<Language>()
      .map_err(|_| "grammar has errors".to_owned())?;

    loading.push(canonical);

    let (languages, _) = bundle.languages_from(loading);

    loading.pop();

    for (name, embedded) in languages {
      language.embed(name, embedded);
    }

    Ok(Some(language))
  }
}
