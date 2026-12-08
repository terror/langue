use {
  langue::{Checker, Language, Server},
  std::{env, fs, io, path::Path, process::ExitCode},
};

fn language(path: &str) -> Option<Language> {
  let source = match fs::read_to_string(path) {
    Ok(source) => source,
    Err(error) => {
      eprintln!("error: failed to read grammar `{path}`: {error}");
      return None;
    }
  };

  let mut language = match source.parse::<Language>() {
    Ok(language) => language,
    Err(diagnostics) => {
      for diagnostic in diagnostics {
        eprintln!("error: {}", diagnostic.message);
      }
      return None;
    }
  };

  let messages = Path::new(path).with_extension("messages");

  let diagnostics = match fs::read_to_string(&messages) {
    Ok(text) => language.messages(&text),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
    Err(error) => {
      eprintln!(
        "error: failed to read messages `{}`: {error}",
        messages.display(),
      );
      return None;
    }
  };

  if !diagnostics.is_empty() {
    for diagnostic in diagnostics {
      eprintln!("error: {}", diagnostic.message);
    }
    return None;
  }

  Some(language)
}

fn main() -> ExitCode {
  let result = match env::args().nth(1) {
    Some(path) => {
      let Some(language) = language(&path) else {
        return ExitCode::FAILURE;
      };

      Server::run_single_threaded(language, ())
    }
    None => Server::run_single_threaded(
      include_str!("../../../examples/langue.langue")
        .parse::<Language>()
        .unwrap(),
      Checker,
    ),
  };

  if let Err(error) = result {
    eprintln!("error: language server failed: {error}");
    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}
