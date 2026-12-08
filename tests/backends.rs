use super::*;

fn render(text: &str, diagnostics: &[Diagnostic]) -> String {
  diagnostics
    .iter()
    .map(|diagnostic| {
      let prefix = &text[..diagnostic.range.start];

      let line = prefix.matches('\n').count() + 1;

      let column = prefix
        .rfind('\n')
        .map_or(prefix, |newline| &prefix[newline + 1..])
        .chars()
        .count()
        + 1;

      let severity = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
      };

      format!("{line}:{column}: {severity}: {}\n", diagnostic.message)
    })
    .collect::<Vec<String>>()
    .concat()
}

#[test]
fn backends() {
  for example in EXAMPLES {
    for backend in Backend::iter().filter(|backend| *backend != Backend::Rust) {
      let snapshots = match backend.generate(example.grammar(), None) {
        Ok(artifacts) => {
          let warnings = backend.approximations(example.grammar());

          artifacts
            .into_iter()
            .map(|artifact| {
              (artifact.path.display().to_string(), artifact.contents)
            })
            .chain((!warnings.is_empty()).then(|| {
              ("warnings".into(), render(example.grammar(), &warnings))
            }))
            .collect::<Vec<(String, String)>>()
        }
        Err(diagnostics) => {
          vec![("errors".into(), render(example.grammar(), &diagnostics))]
        }
      };

      insta::with_settings!(
        {
          omit_expression => true,
          prepend_module_to_snapshot => false,
          snapshot_path => format!("backends/{backend}/{}", example.name),
        },
        {
          for (name, contents) in snapshots {
            assert_snapshot!(name, contents);
          }
        }
      );
    }
  }
}

#[test]
#[ignore = "runs the tree-sitter CLI"]
fn scanner() {
  #[track_caller]
  fn case(grammar: &str, sample: &str, valid: bool) {
    let tempdir = TempDir::new().unwrap();

    for artifact in Backend::TreeSitter.generate(grammar, None).unwrap() {
      let path = tempdir.path().join(&artifact.path);
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, artifact.contents).unwrap();
    }

    fs::write(tempdir.path().join("sample"), sample).unwrap();

    for (arguments, success) in [
      (&["generate"][..], true),
      (&["parse", "--quiet", "sample"], valid),
    ] {
      let output = Command::new("tree-sitter")
        .args(arguments)
        .current_dir(tempdir.path())
        .output()
        .unwrap();

      assert_eq!(
        output.status.success(),
        success,
        "{}{}",
        str::from_utf8(&output.stdout).unwrap(),
        str::from_utf8(&output.stderr).unwrap(),
      );
    }
  }

  case(
    &fs::read_to_string("examples/python.langue").unwrap(),
    &fs::read_to_string("examples/python.py").unwrap(),
    true,
  );

  case(
    &fs::read_to_string("examples/ini.langue").unwrap(),
    &fs::read_to_string("examples/ini.ini").unwrap(),
    true,
  );

  case(
    &fs::read_to_string("examples/nix.langue").unwrap(),
    &fs::read_to_string("examples/nix.nix").unwrap(),
    true,
  );

  case(
    indoc! {r#"
      grammar foo;

      mode string;

      layout indent: indent;
      layout dedent: dedent;
      layout newline: newline;

      token name = /[a-z]+/;
      token open = /"/ @push(string);
      token text = /[^"]+/ @mode(string);
      token close = /"/ @mode(string) @pop;
      trivia whitespace = /\s+/;
      trivia comment = /\/\/[^\n]*/;

      File = Statement*;
      Statement @inline = Block | Line;
      Block = name ':' @immediate newline indent Statement+ dedent;
      Line = '/'? name String? newline;
      String = open text? close;
    "#},
    indoc! {r#"
      foo:
        bar "baz
      qux"
      // quux
        corge
      /grault
    "#},
    true,
  );

  let immediate = indoc! {r#"
    grammar foo;

    mode bar;

    token name = /[a-z]+/;
    token open = /"/ @push(bar);
    token close = /"/ @mode(bar) @pop;
    trivia whitespace = /\s+/;

    File = Item*;
    Item @inline = Member | String;
    Member = name ('.' @immediate name)*;
    String = open close;
  "#};

  case(immediate, "foo.bar baz \"\"\n", true);

  case(immediate, "foo .bar\n", false);
}
