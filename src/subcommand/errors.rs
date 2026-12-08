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
  #[arg(default_value_t = 0, long, help = "Sampling seed")]
  seed: u64,
}

impl Errors {
  pub(crate) fn run(self) -> Result {
    let language = language(&self.grammar)?;

    let catalogue = Catalogue::new(&language, self.seed, self.count);

    let mut separator = "";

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

      print(format!(
        "{separator}# {}\n{example}\n{message}\n",
        state.rule
      ))?;

      separator = "\n";
    }

    Ok(())
  }
}
