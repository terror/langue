use super::*;

pub(crate) struct Example {
  pub(crate) comment: &'static str,
  pub(crate) lark: bool,
  pub(crate) name: &'static str,
  pub(crate) samples: &'static [&'static str],
}

pub(crate) const EXAMPLES: &[Example] = &[
  Example {
    comment: "# foo",
    lark: true,
    name: "graphql",
    samples: &["graphql.graphql"],
  },
  Example {
    comment: "; foo",
    lark: false,
    name: "ini",
    samples: &["ini.ini"],
  },
  Example {
    comment: "",
    lark: true,
    name: "json",
    samples: &["json.json"],
  },
  Example {
    comment: "# foo",
    lark: false,
    name: "just",
    samples: &["just.just"],
  },
  Example {
    comment: "// foo",
    lark: false,
    name: "langue",
    samples: &["langue.langue", "lua.langue"],
  },
  Example {
    comment: "-- foo",
    lark: false,
    name: "lua",
    samples: &["lua.lua"],
  },
  Example {
    comment: "# foo",
    lark: false,
    name: "modules",
    samples: &["modules.mod"],
  },
  Example {
    comment: "# foo",
    lark: false,
    name: "nix",
    samples: &["nix.nix"],
  },
  Example {
    comment: "# foo",
    lark: false,
    name: "python",
    samples: &["python.py"],
  },
  Example {
    comment: "# foo",
    lark: false,
    name: "queries",
    samples: &["queries.q"],
  },
  Example {
    comment: "-- foo",
    lark: false,
    name: "sql",
    samples: &["sql.sql"],
  },
  Example {
    comment: "// foo",
    lark: false,
    name: "struk",
    samples: &["struk.struk"],
  },
  Example {
    comment: "# foo",
    lark: false,
    name: "toml",
    samples: &["toml.toml"],
  },
];

static GRAMMARS: LazyLock<BTreeMap<&'static str, (String, Language)>> =
  LazyLock::new(|| {
    EXAMPLES
      .iter()
      .map(|example| {
        let grammar =
          fs::read_to_string(format!("examples/{}.langue", example.name))
            .unwrap();
        let language = grammar.parse::<Language>().unwrap();
        (example.name, (grammar, language))
      })
      .collect()
  });

impl Example {
  pub(crate) fn fixture(&self) -> Fixture {
    fs::read_to_string(format!("tests/fixtures/{}.test", self.name))
      .unwrap()
      .parse::<Fixture>()
      .unwrap()
  }

  pub(crate) fn grammar(&self) -> &'static str {
    &GRAMMARS[self.name].0
  }

  pub(crate) fn language(&self) -> &'static Language {
    &GRAMMARS[self.name].1
  }

  pub(crate) fn samples(&self) -> impl Iterator<Item = String> {
    self
      .samples
      .iter()
      .map(|sample| fs::read_to_string(format!("examples/{sample}")).unwrap())
  }
}

#[test]
fn registered() {
  #[track_caller]
  fn case(path: &str, pattern: &str, message: &str) {
    let pattern = Regex::new(pattern).unwrap();

    assert_eq!(
      pattern
        .captures_iter(&fs::read_to_string(path).unwrap())
        .map(|captures| captures[1].to_owned())
        .collect::<BTreeSet<String>>(),
      names(),
      "{message}",
    );
  }

  fn names() -> BTreeSet<String> {
    EXAMPLES
      .iter()
      .map(|example| example.name.to_owned())
      .collect()
  }

  let files = fs::read_dir("examples")
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect::<BTreeSet<String>>();

  let registered = EXAMPLES
    .iter()
    .flat_map(|example| {
      example
        .samples
        .iter()
        .map(ToString::to_string)
        .chain([format!("{}.langue", example.name)])
    })
    .collect::<BTreeSet<String>>();

  assert_eq!(
    files, registered,
    "register every file in examples/ in EXAMPLES in tests/example.rs",
  );

  let fixtures = fs::read_dir("tests/fixtures")
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect::<BTreeSet<String>>();

  assert_eq!(
    fixtures,
    names()
      .iter()
      .map(|name| format!("{name}.test"))
      .collect::<BTreeSet<String>>(),
    "add tests/fixtures/<name>.test for every example",
  );

  case(
    "fuzz/fuzz_targets/parse.rs",
    r"examples/([a-z]+)\.langue",
    "include every example in fuzz/fuzz_targets/parse.rs",
  );

  case(
    "www/src/lib/examples.ts",
    r"examples/([a-z]+)\.langue\?raw",
    "import every example in www/src/lib/examples.ts",
  );
}
