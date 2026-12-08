use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Errors {
  #[arg(
    default_value_t = 100,
    long,
    help = "Number of sample programs to search for error states"
  )]
  count: usize,
  grammar: PathBuf,
  #[arg(
    long,
    help = "Check a messages file, failing if any error state has no message"
  )]
  messages: Option<PathBuf>,
  #[arg(default_value_t = 0, long, help = "Sampling seed")]
  seed: u64,
}

impl Errors {
  pub(crate) fn run(self) -> Result {
    let mut language = grammar(&self.grammar, str::parse::<Language>)?;

    messages(&mut language, self.messages.as_deref())?;

    let catalogue = Catalogue::new(&language, self.seed, self.count);

    let mut missing = 0usize;

    for state in catalogue.states {
      let (Some(example), Some(message)) = (state.example, state.message)
      else {
        continue;
      };

      if state.custom {
        continue;
      }

      let example = if example.is_empty() {
        ">".into()
      } else {
        example
          .lines()
          .map(|line| format!("> {line}"))
          .collect::<Vec<String>>()
          .join("\n")
      };

      let separator = if missing > 0 { "\n" } else { "" };

      print(format!(
        "{separator}# {}\n{example}\n{message}\n",
        state.rule
      ))?;

      missing += 1;
    }

    if let Some(path) = self.messages {
      ensure!(missing == 0, error::Unmessaged { missing, path });
    }

    Ok(())
  }
}
