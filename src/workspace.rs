use super::*;

pub struct Workspace {
  project: Project<PathBuf, Unit>,
  texts: HashMap<FileId, String>,
}

impl Workspace {
  #[must_use]
  pub fn diagnostics(
    &self,
    language: &Language,
    file: FileId,
  ) -> Vec<Diagnostic> {
    self.project.get(file).map_or_default(|unit| {
      unit.diagnostics(language, &(), &self.project, file)
    })
  }

  #[must_use]
  pub fn files(&self) -> Vec<(FileId, &Path, &str)> {
    self
      .project
      .iter()
      .filter_map(|(file, path, _)| {
        Some((file, path.as_path(), self.texts.get(&file)?.as_str()))
      })
      .collect()
  }

  pub fn insert(
    &mut self,
    language: &Language,
    path: &Path,
    text: String,
  ) -> FileId {
    let (file, _) = self.project.insert(
      language,
      Self::normalize(path),
      Unit::new(language, &text),
    );

    self.texts.insert(file, text);

    file
  }

  #[must_use]
  pub fn missing(&self) -> Vec<PathBuf> {
    self
      .project
      .iter()
      .flat_map(|(file, _, _)| self.project.imports(file))
      .filter(|path| self.project.id(path).is_none())
      .cloned()
      .collect::<BTreeSet<PathBuf>>()
      .into_iter()
      .collect()
  }

  #[must_use]
  pub fn new(language: &Language) -> Self {
    Self {
      project: Project::new(language, |base: &PathBuf, path| {
        Some(Self::normalize(&base.parent()?.join(path)))
      }),
      texts: HashMap::new(),
    }
  }

  pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
      match component {
        Component::CurDir => {}
        Component::ParentDir if normalized.file_name().is_some() => {
          normalized.pop();
        }
        component => normalized.push(component),
      }
    }

    normalized
  }

  fn relative(from: &Path, to: &Path) -> Option<String> {
    let base = from.parent()?;

    let common = base
      .components()
      .zip(to.components())
      .take_while(|(base, to)| base == to)
      .count();

    let parents = base.components().skip(common).map(|_| Some(".."));

    let components = to
      .components()
      .skip(common)
      .map(|component| component.as_os_str().to_str());

    let components =
      parents.chain(components).collect::<Option<Vec<&str>>>()?;

    Some(components.join("/"))
  }

  pub fn rewrite(
    &self,
    language: &Language,
    search: &Search,
    replacement: &str,
  ) -> Result<Vec<(PathBuf, String)>, ProjectRewriteError<PathBuf>> {
    rewrite_project(language, &self.project, search, replacement, |from, to| {
      Self::relative(from, to)
    })
  }
}
