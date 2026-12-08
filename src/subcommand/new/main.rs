use langue::{Diagnostic, Severity};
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
        let prefix = &text[..diagnostic.range.start];

        let start = prefix.rfind('\n').map_or(0, |newline| newline + 1);

        let line = prefix.matches('\n').count() + 1;

        let column = prefix[start..].chars().count() + 1;

        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };

        eprintln!("{path}:{line}:{column}: {severity}: {}", diagnostic.message);
    }

    if analysis.diagnostics.iter().any(Diagnostic::is_error) {
        return ExitCode::FAILURE;
    }

    let root = analysis.parse.syntax();

    for program in root.children().filter_map({{name}}::Program::cast) {
        for statement in program.statements() {
            if let Some(name) = statement.name() {
                println!("{}", name.text());
            }
        }
    }

    ExitCode::SUCCESS
}
