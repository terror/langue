use super::*;

pub(crate) struct TreeSitterScanner<'a> {
  pub(crate) language: &'a Language,
  pub(crate) name: &'a str,
  pub(crate) tables: Vec<DfaTable>,
}

impl TreeSitterScanner<'_> {
  fn index(&self, kind: Option<SyntaxKind>) -> i64 {
    kind
      .and_then(|kind| {
        self
          .language
          .patterns
          .iter()
          .position(|(other, _)| *other == kind)
      })
      .and_then(|index| i64::try_from(index).ok())
      .unwrap_or(-1)
  }

  fn write_array(
    f: &mut Formatter,
    kind: &str,
    name: &str,
    rows: impl IntoIterator<Item = Vec<i64>>,
  ) -> fmt::Result {
    writeln!(f)?;
    writeln!(f, "static const {kind} {name}[] = {{")?;

    for row in rows {
      let row = row
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<String>>()
        .join(", ");

      writeln!(f, "  {row},")?;
    }

    writeln!(f, "}};")
  }

  fn write_scan(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(f)?;
    writeln!(
      f,
      "static unsigned encode(int32_t character, uint8_t *bytes) {{"
    )?;
    writeln!(f, "  if (character < 0x80) {{")?;
    writeln!(f, "    bytes[0] = (uint8_t)character;")?;
    writeln!(f, "    return 1;")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  if (character < 0x800) {{")?;
    writeln!(f, "    bytes[0] = (uint8_t)(0xC0 | (character >> 6));")?;
    writeln!(f, "    bytes[1] = (uint8_t)(0x80 | (character & 0x3F));")?;
    writeln!(f, "    return 2;")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  if (character < 0x10000) {{")?;
    writeln!(f, "    bytes[0] = (uint8_t)(0xE0 | (character >> 12));")?;
    writeln!(
      f,
      "    bytes[1] = (uint8_t)(0x80 | ((character >> 6) & 0x3F));"
    )?;
    writeln!(f, "    bytes[2] = (uint8_t)(0x80 | (character & 0x3F));")?;
    writeln!(f, "    return 3;")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  bytes[0] = (uint8_t)(0xF0 | (character >> 18));")?;
    writeln!(
      f,
      "  bytes[1] = (uint8_t)(0x80 | ((character >> 12) & 0x3F));"
    )?;
    writeln!(
      f,
      "  bytes[2] = (uint8_t)(0x80 | ((character >> 6) & 0x3F));"
    )?;
    writeln!(f, "  bytes[3] = (uint8_t)(0x80 | (character & 0x3F));")?;
    writeln!(f, "  return 4;")?;
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(
      f,
      "bool tree_sitter_{}_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {{",
      self.name,
    )?;
    writeln!(f, "  Scanner *scanner = payload;")?;
    writeln!(f)?;
    writeln!(
      f,
      "  const Dfa *dfa = &DFAS[scanner->depth == 0 ? 0 : scanner->modes[scanner->depth - 1]];"
    )?;
    writeln!(f)?;
    writeln!(f, "  uint32_t state = 1;")?;
    writeln!(f, "  int32_t token = -1;")?;
    writeln!(f, "  bool advanced = false;")?;
    writeln!(f)?;
    writeln!(f, "  while (!lexer->eof(lexer)) {{")?;
    writeln!(f, "    uint8_t bytes[4];")?;
    writeln!(f, "    unsigned length = encode(lexer->lookahead, bytes);")?;
    writeln!(f)?;
    writeln!(
      f,
      "    state = dfa->transitions[state * dfa->width + dfa->classes[bytes[0]]];"
    )?;
    writeln!(f)?;
    writeln!(f, "    if (advanced && dfa->accepts[state] >= 0) {{")?;
    writeln!(f, "      token = dfa->accepts[state];")?;
    writeln!(f, "      lexer->mark_end(lexer);")?;
    writeln!(f, "    }}")?;
    writeln!(f)?;
    writeln!(
      f,
      "    for (unsigned i = 1; i < length && state != 0; i++) {{"
    )?;
    writeln!(
      f,
      "      state = dfa->transitions[state * dfa->width + dfa->classes[bytes[i]]];"
    )?;
    writeln!(f, "    }}")?;
    writeln!(f)?;
    writeln!(f, "    if (state == 0) break;")?;
    writeln!(f)?;
    writeln!(f, "    lexer->advance(lexer, false);")?;
    writeln!(f, "    advanced = true;")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(
      f,
      "  if (advanced && state != 0 && lexer->eof(lexer) && dfa->ends[state] >= 0) {{"
    )?;
    writeln!(f, "    token = dfa->ends[state];")?;
    writeln!(f, "    lexer->mark_end(lexer);")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  if (token < 0) return false;")?;
    writeln!(f)?;
    writeln!(f, "  if (ACTIONS[token] == -2 && scanner->depth > 0) {{")?;
    writeln!(f, "    scanner->depth--;")?;
    writeln!(
      f,
      "  }} else if (ACTIONS[token] >= 0 && scanner->depth < MAX_MODES) {{"
    )?;
    writeln!(
      f,
      "    scanner->modes[scanner->depth++] = (uint16_t)ACTIONS[token];"
    )?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(
      f,
      "  if (!valid_symbols[token] && CONTEXTUAL[token] >= 0 && valid_symbols[CONTEXTUAL[token]]) {{"
    )?;
    writeln!(f, "    token = CONTEXTUAL[token];")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  lexer->result_symbol = (TSSymbol)token;")?;
    writeln!(f, "  return true;")?;
    writeln!(f, "}}")
  }

  fn write_state(&self, f: &mut Formatter) -> fmt::Result {
    let name = self.name;

    writeln!(f)?;
    writeln!(
      f,
      "void *tree_sitter_{name}_external_scanner_create(void) {{"
    )?;
    writeln!(f, "  return calloc(1, sizeof(Scanner));")?;
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(
      f,
      "void tree_sitter_{name}_external_scanner_destroy(void *payload) {{"
    )?;
    writeln!(f, "  free(payload);")?;
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(
      f,
      "unsigned tree_sitter_{name}_external_scanner_serialize(void *payload, char *buffer) {{"
    )?;
    writeln!(f, "  Scanner *scanner = payload;")?;
    writeln!(f, "  unsigned size = scanner->depth * sizeof(uint16_t);")?;
    writeln!(f, "  memcpy(buffer, scanner->modes, size);")?;
    writeln!(f, "  return size;")?;
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(
      f,
      "void tree_sitter_{name}_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {{"
    )?;
    writeln!(f, "  Scanner *scanner = payload;")?;
    writeln!(f, "  scanner->depth = length / sizeof(uint16_t);")?;
    writeln!(
      f,
      "  memcpy(scanner->modes, buffer, scanner->depth * sizeof(uint16_t));"
    )?;
    writeln!(f, "}}")
  }

  fn write_tables(&self, f: &mut Formatter) -> fmt::Result {
    for (mode, table) in self.tables.iter().enumerate() {
      Self::write_array(
        f,
        "uint8_t",
        &format!("CLASSES_{mode}"),
        table
          .classes
          .chunks(16)
          .map(|chunk| chunk.iter().map(|class| i64::from(*class)).collect()),
      )?;

      Self::write_array(
        f,
        "uint32_t",
        &format!("TRANSITIONS_{mode}"),
        table.transitions.iter().map(|row| {
          row
            .iter()
            .map(|state| i64::try_from(*state).unwrap_or_default())
            .collect()
        }),
      )?;

      Self::write_array(
        f,
        "int16_t",
        &format!("ACCEPTS_{mode}"),
        table
          .accepts
          .chunks(16)
          .map(|chunk| chunk.iter().map(|kind| self.index(*kind)).collect()),
      )?;

      Self::write_array(
        f,
        "int16_t",
        &format!("ENDS_{mode}"),
        table
          .ends
          .chunks(16)
          .map(|chunk| chunk.iter().map(|kind| self.index(*kind)).collect()),
      )?;
    }

    writeln!(f)?;
    writeln!(f, "static const Dfa DFAS[] = {{")?;

    for (mode, table) in self.tables.iter().enumerate() {
      writeln!(
        f,
        "  {{CLASSES_{mode}, {}, TRANSITIONS_{mode}, ACCEPTS_{mode}, ENDS_{mode}}},",
        table.transitions[0].len(),
      )?;
    }

    writeln!(f, "}};")?;

    let actions = self
      .language
      .patterns
      .iter()
      .map(|(kind, _)| match self.language.modes.action(*kind) {
        Some(Action::Pop) => -2,
        Some(Action::Push(mode)) => i64::try_from(mode).unwrap_or(-1),
        None => -1,
      })
      .collect::<Vec<i64>>();

    Self::write_array(
      f,
      "int16_t",
      "ACTIONS",
      actions.chunks(16).map(<[i64]>::to_vec),
    )?;

    let contextual = self
      .language
      .patterns
      .iter()
      .map(|(kind, _)| self.index(self.language.contextual(*kind)))
      .collect::<Vec<i64>>();

    Self::write_array(
      f,
      "int16_t",
      "CONTEXTUAL",
      contextual.chunks(16).map(<[i64]>::to_vec),
    )
  }
}

impl Display for TreeSitterScanner<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(f, "#include \"tree_sitter/parser.h\"")?;
    writeln!(f)?;
    writeln!(f, "#include <stdbool.h>")?;
    writeln!(f, "#include <stdint.h>")?;
    writeln!(f, "#include <stdlib.h>")?;
    writeln!(f, "#include <string.h>")?;
    writeln!(f)?;
    writeln!(f, "#define MAX_MODES 512")?;
    writeln!(f)?;
    writeln!(f, "typedef struct {{")?;
    writeln!(f, "  uint32_t depth;")?;
    writeln!(f, "  uint16_t modes[MAX_MODES];")?;
    writeln!(f, "}} Scanner;")?;
    writeln!(f)?;
    writeln!(f, "typedef struct {{")?;
    writeln!(f, "  const uint8_t *classes;")?;
    writeln!(f, "  uint32_t width;")?;
    writeln!(f, "  const uint32_t *transitions;")?;
    writeln!(f, "  const int16_t *accepts;")?;
    writeln!(f, "  const int16_t *ends;")?;
    writeln!(f, "}} Dfa;")?;

    self.write_tables(f)?;
    self.write_state(f)?;
    self.write_scan(f)
  }
}
