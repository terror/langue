use langue::Diagnostic;
use std::{env, fs, process::ExitCode};

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: {{name}} <file>");
        return ExitCode::FAILURE;
    };

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("error: failed to read `{path}`: {error}");
            return ExitCode::FAILURE;
        }
    };

    let analysis = langue::Analysis::new(&{{name}}::language(), &text);

    for diagnostic in &analysis.diagnostics {
        eprintln!("{path}:{}", diagnostic.display(&text));
    }

    if analysis.diagnostics.iter().any(Diagnostic::is_error) {
        return ExitCode::FAILURE;
    }

    let root = analysis.parse.syntax();

    for program in root.children().filter_map({{name}}::syntax::Program::cast) {
        for statement in program.statements() {
            if let Some(name) = statement.name() {
                println!("{}", name.text());
            }
        }
    }

    ExitCode::SUCCESS
}
