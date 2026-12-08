use {
  langue::{Checker, LANGUE_GRAMMAR, Language, Server},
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

  let mut language = parse(&source)?;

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
  let result = if let Some(path) = env::args().nth(1) {
    let Some(language) = language(&path) else {
      return ExitCode::FAILURE;
    };

    Server::run_single_threaded(language, ())
  } else {
    let Some(language) = parse(LANGUE_GRAMMAR) else {
      return ExitCode::FAILURE;
    };

    Server::run_single_threaded(language, Checker)
  };

  if let Err(error) = result {
    eprintln!("error: language server failed: {error}");
    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}

fn parse(source: &str) -> Option<Language> {
  match source.parse::<Language>() {
    Ok(language) => Some(language),
    Err(diagnostics) => {
      for diagnostic in diagnostics {
        eprintln!("error: {}", diagnostic.message);
      }
      None
    }
  }
}
