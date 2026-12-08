use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Diff {
  #[arg(index = 1)]
  grammar: PathBuf,
  #[arg(index = 3)]
  new: PathBuf,
  #[arg(index = 2)]
  old: PathBuf,
  #[arg(long = "format", value_enum, default_value_t, help = "Output format")]
  output: OutputFormat,
}

impl Diff {
  fn excerpt(text: &str) -> String {
    match text.split_once('\n') {
      Some((first, _)) => format!("`{first}…`"),
      None => format!("`{text}`"),
    }
  }

  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let old = input(Some(&self.old))?;

    let new = input(Some(&self.new))?;

    let changes = diff(&language, &old, &new);

    if let OutputFormat::Json = self.output {
      return print_json(&Changes::new(&language, &old, &new, &changes));
    }

    for change in changes {
      let kind = language.name(change.kind());

      let line = match change {
        Change::Delete { old: range, .. } => format!(
          "- {}:{} {kind} {}\n",
          self.old.display(),
          Position::new(&old, range.start),
          Self::excerpt(&old[range]),
        ),
        Change::Insert { new: range, .. } => format!(
          "+ {}:{} {kind} {}\n",
          self.new.display(),
          Position::new(&new, range.start),
          Self::excerpt(&new[range]),
        ),
        Change::Rename {
          new: new_range,
          old: old_range,
          references,
          ..
        } => format!(
          "R {}:{} {kind} {} -> {}:{} {} ({references} reference{})\n",
          self.old.display(),
          Position::new(&old, old_range.start),
          Self::excerpt(&old[old_range]),
          self.new.display(),
          Position::new(&new, new_range.start),
          Self::excerpt(&new[new_range]),
          if references == 1 { "" } else { "s" },
        ),
        Change::Update {
          new: new_range,
          old: old_range,
          ..
        } => format!(
          "~ {}:{} {kind} {} -> {}:{} {}\n",
          self.old.display(),
          Position::new(&old, old_range.start),
          Self::excerpt(&old[old_range]),
          self.new.display(),
          Position::new(&new, new_range.start),
          Self::excerpt(&new[new_range]),
        ),
      };

      print(line)?;
    }

    Ok(())
  }
}
