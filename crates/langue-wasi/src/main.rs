use {
  langue::{Checker, Language, Server},
  std::{env, fs, process::ExitCode},
};

fn main() -> ExitCode {
  let result = match env::args().nth(1) {
    Some(path) => {
      let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
          eprintln!("error: failed to read grammar `{path}`: {error}");
          return ExitCode::FAILURE;
        }
      };

      let language = match source.parse::<Language>() {
        Ok(language) => language,
        Err(diagnostics) => {
          for diagnostic in diagnostics {
            eprintln!("error: {}", diagnostic.message);
          }
          return ExitCode::FAILURE;
        }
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
