#![no_main]

use {langue::Language, libfuzzer_sys::fuzz_target, std::sync::LazyLock};

static LANGUAGES: LazyLock<Vec<Language>> = LazyLock::new(|| {
  [
    include_str!("../../examples/graphql.langue"),
    include_str!("../../examples/ini.langue"),
    include_str!("../../examples/json.langue"),
    include_str!("../../examples/just.langue"),
    include_str!("../../examples/langue.langue"),
    include_str!("../../examples/lua.langue"),
    include_str!("../../examples/modules.langue"),
    include_str!("../../examples/nix.langue"),
    include_str!("../../examples/python.langue"),
    include_str!("../../examples/queries.langue"),
    include_str!("../../examples/sql.langue"),
    include_str!("../../examples/struk.langue"),
    include_str!("../../examples/toml.langue"),
  ]
  .into_iter()
  .map(|grammar| grammar.parse().unwrap())
  .collect()
});

fuzz_target!(|input: (u8, &str)| {
  let (index, text) = input;

  let language = &LANGUAGES[usize::from(index) % LANGUAGES.len()];

  assert_eq!(language.parse(text).green.to_string(), text);

  if let Ok(formatted) = langue::format(language, text) {
    assert!(language.parse(&formatted).errors.is_empty());
  }
});
