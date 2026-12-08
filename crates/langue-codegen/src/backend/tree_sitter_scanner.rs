use super::*;

const EOF: &str = indoc! {r#"
  #include "tree_sitter/parser.h"

  #include <stdbool.h>

  enum TokenType {
    END_OF_FILE,
  };

  void *tree_sitter_NAME_external_scanner_create(void) {
    return NULL;
  }

  void tree_sitter_NAME_external_scanner_destroy(void *payload) {}

  unsigned tree_sitter_NAME_external_scanner_serialize(void *payload, char *buffer) {
    return 0;
  }

  void tree_sitter_NAME_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {}

  bool tree_sitter_NAME_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
    if (valid_symbols[END_OF_FILE] && lexer->eof(lexer)) {
      lexer->result_symbol = END_OF_FILE;
      return true;
    }

    return false;
  }
"#};

const EXACT: &str = indoc! {r"

  #define PHASE_NONE 0
  #define PHASE_NEWLINE 1
  #define PHASE_LINE 2

  static bool space(int32_t character) {
    return (character >= 0x09 && character <= 0x0D)
      || character == 0x20
      || character == 0x85
      || character == 0xA0
      || character == 0x1680
      || (character >= 0x2000 && character <= 0x200A)
      || character == 0x2028
      || character == 0x2029
      || character == 0x202F
      || character == 0x205F
      || character == 0x3000;
  }

  static void measure(Text *text, int32_t character) {
    if (text->first < 0) text->first = character;
    text->last = character;
    if (!space(character)) text->blank = false;

    if (character == '\n') {
      text->newline = true;
      text->column = 0;
      text->alternate = 0;
    } else if (character == '\t') {
      text->column = text->column / 8 * 8 + 8;
      text->alternate++;
    } else if (character == '\f') {
      text->column = 0;
      text->alternate = 0;
    } else {
      text->column++;
      text->alternate++;
    }
  }

  static int32_t run(const Scanner *scanner, const Dfa *dfa, TSLexer *lexer, bool trivia, Text *result, bool *marked) {
    uint32_t state = 1;
    int32_t token = -1;
    bool advanced = false;
    bool moved = false;
    Text text = {scanner->column, scanner->alternate, true, false, -1, -1};

    while (!lexer->eof(lexer)) {
      int32_t character = lexer->lookahead;
      uint8_t bytes[4];
      unsigned length = encode(character, bytes);

      state = dfa->transitions[state * dfa->width + dfa->classes[bytes[0]]];

      if (advanced && dfa->accepts[state] >= 0) {
        token = dfa->accepts[state];
        *result = text;
        *marked = !trivia;
        moved = false;
        if (!trivia) lexer->mark_end(lexer);
      }

      for (unsigned i = 1; i < length && state != 0; i++) {
        state = dfa->transitions[state * dfa->width + dfa->classes[bytes[i]]];
      }

      if (state == 0) break;

      lexer->advance(lexer, false);
      measure(&text, character);
      advanced = true;
      moved = true;
    }

    if (advanced && state != 0 && lexer->eof(lexer) && dfa->ends[state] >= 0) {
      token = dfa->ends[state];
      *result = text;
      moved = false;
    }

    if (token >= 0 && !moved && (!trivia || TRIVIA[token])) {
      lexer->mark_end(lexer);
      *marked = true;
    }

    return token;
  }

  static uint16_t current(const Scanner *scanner) {
    return scanner->indent_depth == 0 ? 0 : scanner->indents[scanner->indent_depth - 1];
  }

  static bool consistent(const Scanner *scanner) {
    if (scanner->column > current(scanner)) {
      uint16_t outer = scanner->indent_depth == 0 ? 0 : scanner->alternates[scanner->indent_depth - 1];
      return scanner->alternate > outer;
    }

    if (scanner->column == 0) return scanner->alternate == 0;

    for (uint32_t i = 0; i < scanner->indent_depth; i++) {
      if (scanner->indents[i] == scanner->column) return scanner->alternates[i] == scanner->alternate;
    }

    return true;
  }

  static int32_t step(Scanner *scanner) {
    if (scanner->phase == PHASE_LINE) {
      while (scanner->column < current(scanner)) {
        uint16_t outer = scanner->indent_depth < 2 ? 0 : scanner->indents[scanner->indent_depth - 2];

        if (DEDENT >= 0 && outer < scanner->column) {
          scanner->indents[scanner->indent_depth - 1] = scanner->column;
          scanner->alternates[scanner->indent_depth - 1] = scanner->alternate;
          scanner->mismatch = true;
          break;
        }

        scanner->indent_depth--;

        if (DEDENT >= 0) return DEDENT;
      }

      scanner->phase = PHASE_NONE;

      if (!consistent(scanner)) return ERROR_SENTINEL;
    }

    if (scanner->mismatch) {
      scanner->mismatch = false;
      return ERROR_SENTINEL;
    }

    if (scanner->column > current(scanner) && scanner->indent_depth < MAX_INDENTS) {
      scanner->indents[scanner->indent_depth] = scanner->column;
      scanner->alternates[scanner->indent_depth] = scanner->alternate;
      scanner->indent_depth++;

      if (INDENT >= 0) return INDENT;
    }

    return -1;
  }

  static void track(Scanner *scanner, int32_t token, const Text *text) {
    if (TRIVIA[token]) {
      if (scanner->content && scanner->brackets == 0 && scanner->depth == 0 && text->blank && text->newline) {
        scanner->content = false;
        scanner->phase = PHASE_NEWLINE;
      }
    } else {
      if (!scanner->content) step(scanner);

      scanner->content = true;

      if (scanner->depth == 0) {
        if (text->last == '(' || text->last == '[' || text->last == '{') {
          scanner->brackets++;
        } else if ((text->first == ')' || text->first == ']' || text->first == '}') && scanner->brackets > 0) {
          scanner->brackets--;
        }
      }
    }

    scanner->column = text->column;
    scanner->alternate = text->alternate;
  }
"};

const EXACT_STATE: &str = indoc! {r"

  static unsigned serialize(const Scanner *scanner, char *buffer) {
    unsigned size = 0;
    buffer[size++] = (char)(scanner->trivia | scanner->content << 1 | scanner->mismatch << 2 | scanner->pending << 3);
    buffer[size++] = (char)scanner->phase;
    memcpy(buffer + size, &scanner->brackets, sizeof(uint16_t));
    size += sizeof(uint16_t);
    memcpy(buffer + size, &scanner->column, sizeof(uint16_t));
    size += sizeof(uint16_t);
    memcpy(buffer + size, &scanner->alternate, sizeof(uint16_t));
    size += sizeof(uint16_t);
    buffer[size++] = (char)scanner->depth;
    memcpy(buffer + size, scanner->modes, scanner->depth * sizeof(uint16_t));
    size += scanner->depth * sizeof(uint16_t);
    buffer[size++] = (char)scanner->indent_depth;
    memcpy(buffer + size, scanner->indents, scanner->indent_depth * sizeof(uint16_t));
    size += scanner->indent_depth * sizeof(uint16_t);
    memcpy(buffer + size, scanner->alternates, scanner->indent_depth * sizeof(uint16_t));
    size += scanner->indent_depth * sizeof(uint16_t);
    return size;
  }

  static void deserialize(Scanner *scanner, const char *buffer, unsigned length) {
    memset(scanner, 0, sizeof(Scanner));

    if (length == 0) return;

    unsigned size = 0;
    uint8_t flags = (uint8_t)buffer[size++];
    scanner->trivia = flags & 1;
    scanner->content = flags & 2;
    scanner->mismatch = flags & 4;
    scanner->pending = flags & 8;
    scanner->phase = (uint8_t)buffer[size++];
    memcpy(&scanner->brackets, buffer + size, sizeof(uint16_t));
    size += sizeof(uint16_t);
    memcpy(&scanner->column, buffer + size, sizeof(uint16_t));
    size += sizeof(uint16_t);
    memcpy(&scanner->alternate, buffer + size, sizeof(uint16_t));
    size += sizeof(uint16_t);
    scanner->depth = (uint8_t)buffer[size++];
    memcpy(scanner->modes, buffer + size, scanner->depth * sizeof(uint16_t));
    size += scanner->depth * sizeof(uint16_t);
    scanner->indent_depth = (uint8_t)buffer[size++];
    memcpy(scanner->indents, buffer + size, scanner->indent_depth * sizeof(uint16_t));
    size += scanner->indent_depth * sizeof(uint16_t);
    memcpy(scanner->alternates, buffer + size, scanner->indent_depth * sizeof(uint16_t));
  }
"};

const EXACT_TYPES: &str = indoc! {r"

  typedef struct {
    bool trivia;
    bool content;
    bool mismatch;
    bool pending;
    uint8_t phase;
    uint16_t brackets;
    uint16_t column;
    uint16_t alternate;
    uint32_t depth;
    uint16_t modes[MAX_MODES];
    uint32_t indent_depth;
    uint16_t indents[MAX_INDENTS];
    uint16_t alternates[MAX_INDENTS];
  } Scanner;

  typedef struct {
    const uint8_t *classes;
    uint32_t width;
    const uint32_t *transitions;
    const int16_t *accepts;
    const int16_t *ends;
  } Dfa;

  typedef struct {
    uint16_t column;
    uint16_t alternate;
    bool blank;
    bool newline;
    int32_t first;
    int32_t last;
  } Text;
"};

const SCAN: &str = indoc! {r"

  static bool scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
    Scanner *scanner = payload;
    bool recovering = valid_symbols[ERROR_SENTINEL];

    lexer->mark_end(lexer);

    if (!recovering && scanner->phase == PHASE_NEWLINE) {
      scanner->phase = PHASE_LINE;

      if (NEWLINE >= 0) {
        scanner->trivia = true;
        lexer->result_symbol = NEWLINE;
        return true;
      }
    }

    if (lexer->eof(lexer)) {
      if (recovering) return false;

      if (scanner->content) {
        scanner->content = false;
        scanner->phase = PHASE_NONE;

        if (NEWLINE >= 0) {
          lexer->result_symbol = NEWLINE;
          return true;
        }
      }

      while (scanner->indent_depth > 0) {
        scanner->indent_depth--;

        if (DEDENT >= 0) {
          lexer->result_symbol = DEDENT;
          return true;
        }
      }

      if (END_OF_FILE >= 0 && valid_symbols[END_OF_FILE]) {
        lexer->result_symbol = END_OF_FILE;
        return true;
      }

      return false;
    }

    const Dfa *dfa = &DFAS[scanner->depth == 0 ? 0 : scanner->modes[scanner->depth - 1]];
    Text text = {0, 0, true, false, -1, -1};

    bool pending = scanner->pending;
    scanner->pending = false;

    if (!recovering && !pending && !scanner->content) {
      Scanner next = *scanner;

      if (step(&next) >= 0) {
        bool marked = false;
        int32_t token = run(scanner, dfa, lexer, true, &text, &marked);

        if (token >= 0 && TRIVIA[token] && marked) return finish(scanner, lexer, valid_symbols, token, &text);

        if (token >= 0 && TRIVIA[token]) {
          scanner->pending = true;
          lexer->result_symbol = (TSSymbol)token;
          return true;
        }

        int32_t layout = step(scanner);
        scanner->trivia = layout == DEDENT;
        lexer->result_symbol = (TSSymbol)layout;
        return true;
      }
    }

    bool marked = false;
    int32_t token = run(scanner, dfa, lexer, false, &text, &marked);

    if (token < 0) return false;

    return finish(scanner, lexer, valid_symbols, token, &text);
  }
"};

pub(crate) struct TreeSitterScanner<'a> {
  pub(crate) comment: Option<String>,
  pub(crate) eof: bool,
  pub(crate) language: &'a Language,
  pub(crate) layouts: Vec<Layout>,
  pub(crate) name: &'a str,
  pub(crate) tables: Option<Vec<DfaTable>>,
}

impl TreeSitterScanner<'_> {
  fn immediate(&self) -> bool {
    self.tables.is_some()
      && self
        .language
        .patterns
        .iter()
        .any(|(kind, _)| self.language.immediate(*kind).is_some())
  }

  fn immediates(&self) -> Vec<i64> {
    self
      .language
      .patterns
      .iter()
      .scan(self.language.patterns.len(), |next, (kind, _)| {
        if self.language.immediate(*kind).is_none() {
          return Some(-1);
        }

        *next += 1;

        Some(i64::try_from(*next - 1).unwrap_or(-1))
      })
      .collect()
  }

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

  fn write_actions(f: &mut Formatter) -> fmt::Result {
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
    writeln!(f)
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

  fn write_comment(&self, f: &mut Formatter) -> fmt::Result {
    let Some(comment) = &self.comment else {
      return Ok(());
    };

    writeln!(f)?;
    writeln!(f, "static bool comment(TSLexer *lexer) {{")?;

    for character in comment.chars() {
      writeln!(
        f,
        "  if (lexer->lookahead != '{}') return false;",
        character.escape_default()
      )?;
      writeln!(f, "  lexer->advance(lexer, true);")?;
    }

    writeln!(f, "  return true;")?;
    writeln!(f, "}}")
  }

  fn write_encode(f: &mut Formatter) -> fmt::Result {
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
    writeln!(f, "}}")
  }

  fn write_eof(&self, f: &mut Formatter) -> fmt::Result {
    if !self.eof {
      return Ok(());
    }

    writeln!(
      f,
      "  if (valid_symbols[END_OF_FILE] && lexer->eof(lexer)) {{"
    )?;
    writeln!(f, "    lexer->result_symbol = END_OF_FILE;")?;
    writeln!(f, "    return true;")?;
    writeln!(f, "  }}")?;
    writeln!(f)
  }

  fn write_exact(&self, f: &mut Formatter) -> fmt::Result {
    f.write_str(EXACT)?;
    writeln!(f)?;
    writeln!(
      f,
      "static bool finish(Scanner *scanner, TSLexer *lexer, const bool *valid_symbols, int32_t token, const Text *text) {{"
    )?;
    writeln!(f, "  track(scanner, token, text);")?;
    writeln!(f)?;
    Self::write_actions(f)?;
    self.write_select(f)?;
    writeln!(f, "}}")?;
    f.write_str(SCAN)?;
    writeln!(f)?;
    writeln!(
      f,
      "bool tree_sitter_{}_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {{",
      self.name,
    )?;
    writeln!(f, "  return scan(payload, lexer, valid_symbols);")?;
    writeln!(f, "}}")
  }

  fn write_exact_state(&self, f: &mut Formatter) -> fmt::Result {
    let name = self.name;

    f.write_str(EXACT_STATE)?;
    writeln!(f)?;
    writeln!(
      f,
      "unsigned tree_sitter_{name}_external_scanner_serialize(void *payload, char *buffer) {{"
    )?;
    writeln!(f, "  return serialize(payload, buffer);")?;
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(
      f,
      "void tree_sitter_{name}_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {{"
    )?;
    writeln!(f, "  deserialize(payload, buffer, length);")?;
    writeln!(f, "}}")
  }

  fn write_exact_types(&self, f: &mut Formatter) -> fmt::Result {
    let undeclared = Layout::VARIANTS
      .iter()
      .filter(|layout| !self.layouts.contains(layout))
      .collect::<Vec<&Layout>>();

    if !undeclared.is_empty() || !self.eof {
      writeln!(f)?;
    }

    for layout in undeclared {
      writeln!(f, "#define {} -1", layout.to_string().to_uppercase())?;
    }

    if !self.eof {
      writeln!(f, "#define END_OF_FILE -1")?;
    }

    f.write_str(EXACT_TYPES)
  }

  fn write_layout(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(f, "  lexer->mark_end(lexer);")?;
    writeln!(f)?;
    writeln!(f, "  bool found_end_of_line = false;")?;
    writeln!(f, "  uint32_t indent_length = 0;")?;
    writeln!(f)?;
    writeln!(f, "  for (;;) {{")?;
    writeln!(f, "    if (lexer->lookahead == '\\n') {{")?;
    writeln!(f, "      found_end_of_line = true;")?;
    writeln!(f, "      indent_length = 0;")?;
    writeln!(f, "      lexer->advance(lexer, true);")?;
    writeln!(
      f,
      "    }} else if (lexer->lookahead == ' ' || lexer->lookahead == '\\t') {{"
    )?;
    writeln!(f, "      indent_length++;")?;
    writeln!(f, "      lexer->advance(lexer, true);")?;
    writeln!(
      f,
      "    }} else if (lexer->lookahead == '\\r' || lexer->lookahead == '\\f') {{"
    )?;
    writeln!(f, "      indent_length = 0;")?;
    writeln!(f, "      lexer->advance(lexer, true);")?;
    writeln!(f, "    }} else if (lexer->eof(lexer)) {{")?;
    writeln!(f, "      found_end_of_line = true;")?;
    writeln!(f, "      indent_length = 0;")?;
    writeln!(f, "      break;")?;

    if self.comment.is_some() {
      writeln!(f, "    }} else if (found_end_of_line && comment(lexer)) {{")?;
      writeln!(
        f,
        "      while (lexer->lookahead != '\\n' && !lexer->eof(lexer)) lexer->advance(lexer, true);"
      )?;
    }

    writeln!(f, "    }} else {{")?;
    writeln!(f, "      break;")?;
    writeln!(f, "    }}")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  if (!found_end_of_line) return false;")?;

    if self.layouts.contains(&Layout::Indent) {
      writeln!(f)?;
      writeln!(
        f,
        "  uint16_t current = scanner->indent_depth == 0 ? 0 : scanner->indents[scanner->indent_depth - 1];"
      )?;
      writeln!(f)?;
      writeln!(
        f,
        "  if (valid_symbols[INDENT] && indent_length > current && scanner->indent_depth < MAX_INDENTS) {{"
      )?;
      writeln!(
        f,
        "    scanner->indents[scanner->indent_depth++] = (uint16_t)indent_length;"
      )?;
      writeln!(f, "    lexer->result_symbol = INDENT;")?;
      writeln!(f, "    return true;")?;
      writeln!(f, "  }}")?;
      writeln!(f)?;
      writeln!(
        f,
        "  if (valid_symbols[DEDENT] && indent_length < current) {{"
      )?;
      writeln!(f, "    scanner->indent_depth--;")?;
      writeln!(f, "    lexer->result_symbol = DEDENT;")?;
      writeln!(f, "    return true;")?;
      writeln!(f, "  }}")?;
    }

    if self.layouts.contains(&Layout::Newline) {
      writeln!(f)?;
      writeln!(f, "  if (valid_symbols[NEWLINE]) {{")?;
      writeln!(f, "    lexer->result_symbol = NEWLINE;")?;
      writeln!(f, "    return true;")?;
      writeln!(f, "  }}")?;
    }

    writeln!(f)?;
    writeln!(f, "  return false;")
  }

  fn write_lex(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(
      f,
      "  const Dfa *dfa = &DFAS[scanner->depth == 0 ? 0 : scanner->modes[scanner->depth - 1]];"
    )?;
    writeln!(f)?;
    writeln!(f, "  int32_t token = run(dfa, lexer, false);")?;
    writeln!(f)?;
    writeln!(f, "  if (token < 0) return false;")?;
    writeln!(f)?;
    Self::write_actions(f)?;
    self.write_select(f)
  }

  fn write_run(f: &mut Formatter) -> fmt::Result {
    writeln!(f)?;
    writeln!(
      f,
      "static int32_t run(const Dfa *dfa, TSLexer *lexer, bool peek) {{"
    )?;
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
    writeln!(f, "      if (!peek) lexer->mark_end(lexer);")?;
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
    writeln!(f, "    lexer->advance(lexer, peek);")?;
    writeln!(f, "    advanced = true;")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(
      f,
      "  if (advanced && state != 0 && lexer->eof(lexer) && dfa->ends[state] >= 0) {{"
    )?;
    writeln!(f, "    token = dfa->ends[state];")?;
    writeln!(f, "    if (!peek) lexer->mark_end(lexer);")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  return token;")?;
    writeln!(f, "}}")
  }

  fn write_scan(&self, f: &mut Formatter) -> fmt::Result {
    let name = self.name;

    let modes = self.tables.is_some();

    let layouts = !self.layouts.is_empty();

    if modes {
      Self::write_encode(f)?;
    } else {
      self.write_comment(f)?;
    }

    if modes && layouts {
      return self.write_exact(f);
    }

    if modes {
      Self::write_run(f)?;
    }

    writeln!(f)?;
    writeln!(
      f,
      "bool tree_sitter_{name}_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {{"
    )?;
    writeln!(f, "  Scanner *scanner = payload;")?;
    writeln!(f)?;
    self.write_eof(f)?;

    if modes {
      self.write_lex(f)?;
    } else {
      writeln!(f, "  if (valid_symbols[ERROR_SENTINEL]) return false;")?;
      writeln!(f)?;
      self.write_layout(f)?;
    }

    writeln!(f, "}}")
  }

  fn write_select(&self, f: &mut Formatter) -> fmt::Result {
    if self.immediate() {
      writeln!(f, "  bool adjacent = !scanner->trivia;")?;
      writeln!(f, "  scanner->trivia = TRIVIA[token];")?;
      writeln!(f)?;
      writeln!(f, "  int32_t contextual = CONTEXTUAL[token];")?;
      writeln!(f)?;
      writeln!(f, "  int32_t candidates[] = {{")?;
      writeln!(f, "    adjacent ? IMMEDIATE[token] : -1,")?;
      writeln!(
        f,
        "    adjacent && contextual >= 0 ? IMMEDIATE[contextual] : -1,"
      )?;
      writeln!(f, "    token,")?;
      writeln!(f, "    contextual,")?;
      writeln!(f, "  }};")?;
      writeln!(f)?;
      writeln!(f, "  for (unsigned i = 0; i < 4; i++) {{")?;
      writeln!(
        f,
        "    if (candidates[i] >= 0 && valid_symbols[candidates[i]]) {{"
      )?;
      writeln!(f, "      token = candidates[i];")?;
      writeln!(f, "      break;")?;
      writeln!(f, "    }}")?;
      writeln!(f, "  }}")?;
      writeln!(f)?;
      writeln!(f, "  lexer->result_symbol = (TSSymbol)token;")?;
      return writeln!(f, "  return true;");
    }

    writeln!(
      f,
      "  if (!valid_symbols[token] && CONTEXTUAL[token] >= 0 && valid_symbols[CONTEXTUAL[token]]) {{"
    )?;
    writeln!(f, "    token = CONTEXTUAL[token];")?;
    writeln!(f, "  }}")?;
    writeln!(f)?;
    writeln!(f, "  lexer->result_symbol = (TSSymbol)token;")?;
    writeln!(f, "  return true;")
  }

  fn write_state(&self, f: &mut Formatter) -> fmt::Result {
    let name = self.name;

    let modes = self.tables.is_some();

    let layouts = !self.layouts.is_empty();

    let trivia = self.immediate();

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

    if modes && layouts {
      return self.write_exact_state(f);
    }

    writeln!(f)?;
    writeln!(
      f,
      "unsigned tree_sitter_{name}_external_scanner_serialize(void *payload, char *buffer) {{"
    )?;
    writeln!(f, "  Scanner *scanner = payload;")?;
    writeln!(f, "  unsigned size = 0;")?;

    if trivia {
      writeln!(f, "  buffer[size++] = (char)scanner->trivia;")?;
    }

    if modes && layouts {
      writeln!(f, "  buffer[size++] = (char)scanner->depth;")?;
    }

    if modes {
      writeln!(
        f,
        "  memcpy(buffer + size, scanner->modes, scanner->depth * sizeof(uint16_t));"
      )?;
      writeln!(f, "  size += scanner->depth * sizeof(uint16_t);")?;
    }

    if layouts {
      writeln!(
        f,
        "  memcpy(buffer + size, scanner->indents, scanner->indent_depth * sizeof(uint16_t));"
      )?;
      writeln!(f, "  size += scanner->indent_depth * sizeof(uint16_t);")?;
    }

    writeln!(f, "  return size;")?;
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(
      f,
      "void tree_sitter_{name}_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {{"
    )?;
    writeln!(f, "  Scanner *scanner = payload;")?;
    writeln!(f, "  memset(scanner, 0, sizeof(Scanner));")?;
    writeln!(f)?;
    writeln!(f, "  if (length == 0) return;")?;
    writeln!(f)?;
    writeln!(f, "  unsigned size = 0;")?;

    if trivia {
      writeln!(f, "  scanner->trivia = buffer[size++];")?;
    }

    if modes && layouts {
      writeln!(f, "  scanner->depth = (uint8_t)buffer[size++];")?;
    } else if modes {
      writeln!(f, "  scanner->depth = (length - size) / sizeof(uint16_t);")?;
    }

    if modes {
      writeln!(
        f,
        "  memcpy(scanner->modes, buffer + size, scanner->depth * sizeof(uint16_t));"
      )?;
    }

    if modes && layouts {
      writeln!(f, "  size += scanner->depth * sizeof(uint16_t);")?;
    }

    if layouts {
      writeln!(
        f,
        "  scanner->indent_depth = (length - size) / sizeof(uint16_t);"
      )?;
      writeln!(
        f,
        "  memcpy(scanner->indents, buffer + size, scanner->indent_depth * sizeof(uint16_t));"
      )?;
    }

    writeln!(f, "}}")
  }

  fn write_tables(
    &self,
    f: &mut Formatter,
    tables: &[DfaTable],
  ) -> fmt::Result {
    for (mode, table) in tables.iter().enumerate() {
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

    for (mode, table) in tables.iter().enumerate() {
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
    )?;

    if self.immediate() {
      let immediates = self.immediates();

      Self::write_array(
        f,
        "int16_t",
        "IMMEDIATE",
        immediates.chunks(16).map(<[i64]>::to_vec),
      )?;
    }

    if !self.immediate() && self.layouts.is_empty() {
      return Ok(());
    }

    let trivia = self
      .language
      .patterns
      .iter()
      .map(|(kind, _)| i64::from(self.language.trivia(*kind)))
      .collect::<Vec<i64>>();

    Self::write_array(
      f,
      "bool",
      "TRIVIA",
      trivia.chunks(16).map(<[i64]>::to_vec),
    )
  }

  fn write_types(&self, f: &mut Formatter) -> fmt::Result {
    let modes = self.tables.is_some();

    let layouts = !self.layouts.is_empty();

    match (modes, layouts) {
      (true, true) => {
        writeln!(f, "#define MAX_MODES 128")?;
        writeln!(f, "#define MAX_INDENTS 128")?;
      }
      (true, false) => writeln!(
        f,
        "#define MAX_MODES {}",
        if self.immediate() { 511 } else { 512 }
      )?,
      (false, _) => writeln!(f, "#define MAX_INDENTS 256")?,
    }

    if layouts {
      writeln!(f)?;
      writeln!(f, "enum TokenType {{")?;

      for (index, layout) in self.layouts.iter().enumerate() {
        let name = layout.to_string().to_uppercase();

        if index == 0 && modes {
          writeln!(
            f,
            "  {name} = {},",
            self.language.patterns.len()
              + self
                .immediates()
                .iter()
                .filter(|index| **index >= 0)
                .count()
          )?;
        } else {
          writeln!(f, "  {name},")?;
        }
      }

      writeln!(f, "  ERROR_SENTINEL,")?;

      if self.eof {
        writeln!(f, "  END_OF_FILE,")?;
      }

      writeln!(f, "}};")?;
    } else if self.eof {
      writeln!(f)?;
      writeln!(f, "enum TokenType {{")?;
      writeln!(
        f,
        "  END_OF_FILE = {},",
        self.language.patterns.len()
          + self
            .immediates()
            .iter()
            .filter(|index| **index >= 0)
            .count()
      )?;
      writeln!(f, "}};")?;
    }

    if modes && layouts {
      return self.write_exact_types(f);
    }

    writeln!(f)?;
    writeln!(f, "typedef struct {{")?;

    if self.immediate() {
      writeln!(f, "  bool trivia;")?;
    }

    if modes {
      writeln!(f, "  uint32_t depth;")?;
      writeln!(f, "  uint16_t modes[MAX_MODES];")?;
    }

    if layouts {
      writeln!(f, "  uint32_t indent_depth;")?;
      writeln!(f, "  uint16_t indents[MAX_INDENTS];")?;
    }

    writeln!(f, "}} Scanner;")?;

    if modes {
      writeln!(f)?;
      writeln!(f, "typedef struct {{")?;
      writeln!(f, "  const uint8_t *classes;")?;
      writeln!(f, "  uint32_t width;")?;
      writeln!(f, "  const uint32_t *transitions;")?;
      writeln!(f, "  const int16_t *accepts;")?;
      writeln!(f, "  const int16_t *ends;")?;
      writeln!(f, "}} Dfa;")?;
    }

    Ok(())
  }
}

impl Display for TreeSitterScanner<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    if self.tables.is_none() && self.layouts.is_empty() {
      return write!(f, "{}", EOF.replace("NAME", self.name));
    }

    writeln!(f, "#include \"tree_sitter/parser.h\"")?;
    writeln!(f)?;
    writeln!(f, "#include <stdbool.h>")?;
    writeln!(f, "#include <stdint.h>")?;
    writeln!(f, "#include <stdlib.h>")?;
    writeln!(f, "#include <string.h>")?;
    writeln!(f)?;

    self.write_types(f)?;

    if let Some(tables) = &self.tables {
      self.write_tables(f, tables)?;
    }

    self.write_state(f)?;
    self.write_scan(f)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn eof() {
    let artifacts = Backend::TreeSitter
      .generate("grammar foo; Bar = 'baz' eof;", None)
      .unwrap();

    assert_eq!(
      artifacts[6].contents,
      indoc! {r#"
        #include "tree_sitter/parser.h"

        #include <stdbool.h>

        enum TokenType {
          END_OF_FILE,
        };

        void *tree_sitter_foo_external_scanner_create(void) {
          return NULL;
        }

        void tree_sitter_foo_external_scanner_destroy(void *payload) {}

        unsigned tree_sitter_foo_external_scanner_serialize(void *payload, char *buffer) {
          return 0;
        }

        void tree_sitter_foo_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {}

        bool tree_sitter_foo_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
          if (valid_symbols[END_OF_FILE] && lexer->eof(lexer)) {
            lexer->result_symbol = END_OF_FILE;
            return true;
          }

          return false;
        }
      "#},
    );
  }

  #[test]
  fn layouts_and_modes() {
    let artifacts = Backend::TreeSitter
      .generate("grammar foo; mode bar; layout baz: newline; token qux = /a/ @push(bar); token quux = /b/ @mode(bar) @pop; Corge = qux quux @immediate baz;", None)
      .unwrap();

    assert_eq!(
      artifacts[6].contents,
      indoc! {r#"
        #include "tree_sitter/parser.h"

        #include <stdbool.h>
        #include <stdint.h>
        #include <stdlib.h>
        #include <string.h>

        #define MAX_MODES 128
        #define MAX_INDENTS 128

        enum TokenType {
          NEWLINE = 3,
          ERROR_SENTINEL,
        };

        #define DEDENT -1
        #define INDENT -1
        #define END_OF_FILE -1

        typedef struct {
          bool trivia;
          bool content;
          bool mismatch;
          bool pending;
          uint8_t phase;
          uint16_t brackets;
          uint16_t column;
          uint16_t alternate;
          uint32_t depth;
          uint16_t modes[MAX_MODES];
          uint32_t indent_depth;
          uint16_t indents[MAX_INDENTS];
          uint16_t alternates[MAX_INDENTS];
        } Scanner;

        typedef struct {
          const uint8_t *classes;
          uint32_t width;
          const uint32_t *transitions;
          const int16_t *accepts;
          const int16_t *ends;
        } Dfa;

        typedef struct {
          uint16_t column;
          uint16_t alternate;
          bool blank;
          bool newline;
          int32_t first;
          int32_t last;
        } Text;

        static const uint8_t CLASSES_0[] = {
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
        };

        static const uint32_t TRANSITIONS_0[] = {
          0, 0, 0,
          0, 2, 0,
          3, 3, 3,
          0, 0, 0,
        };

        static const int16_t ACCEPTS_0[] = {
          -1, -1, -1, 0,
        };

        static const int16_t ENDS_0[] = {
          -1, -1, 0, -1,
        };

        static const uint8_t CLASSES_1[] = {
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
          0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
          2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
        };

        static const uint32_t TRANSITIONS_1[] = {
          0, 0, 0,
          0, 2, 0,
          3, 3, 3,
          0, 0, 0,
        };

        static const int16_t ACCEPTS_1[] = {
          -1, -1, -1, 1,
        };

        static const int16_t ENDS_1[] = {
          -1, -1, 1, -1,
        };

        static const Dfa DFAS[] = {
          {CLASSES_0, 3, TRANSITIONS_0, ACCEPTS_0, ENDS_0},
          {CLASSES_1, 3, TRANSITIONS_1, ACCEPTS_1, ENDS_1},
        };

        static const int16_t ACTIONS[] = {
          1, -2,
        };

        static const int16_t CONTEXTUAL[] = {
          -1, -1,
        };

        static const int16_t IMMEDIATE[] = {
          -1, 2,
        };

        static const bool TRIVIA[] = {
          0, 0,
        };

        void *tree_sitter_foo_external_scanner_create(void) {
          return calloc(1, sizeof(Scanner));
        }

        void tree_sitter_foo_external_scanner_destroy(void *payload) {
          free(payload);
        }

        static unsigned serialize(const Scanner *scanner, char *buffer) {
          unsigned size = 0;
          buffer[size++] = (char)(scanner->trivia | scanner->content << 1 | scanner->mismatch << 2 | scanner->pending << 3);
          buffer[size++] = (char)scanner->phase;
          memcpy(buffer + size, &scanner->brackets, sizeof(uint16_t));
          size += sizeof(uint16_t);
          memcpy(buffer + size, &scanner->column, sizeof(uint16_t));
          size += sizeof(uint16_t);
          memcpy(buffer + size, &scanner->alternate, sizeof(uint16_t));
          size += sizeof(uint16_t);
          buffer[size++] = (char)scanner->depth;
          memcpy(buffer + size, scanner->modes, scanner->depth * sizeof(uint16_t));
          size += scanner->depth * sizeof(uint16_t);
          buffer[size++] = (char)scanner->indent_depth;
          memcpy(buffer + size, scanner->indents, scanner->indent_depth * sizeof(uint16_t));
          size += scanner->indent_depth * sizeof(uint16_t);
          memcpy(buffer + size, scanner->alternates, scanner->indent_depth * sizeof(uint16_t));
          size += scanner->indent_depth * sizeof(uint16_t);
          return size;
        }

        static void deserialize(Scanner *scanner, const char *buffer, unsigned length) {
          memset(scanner, 0, sizeof(Scanner));

          if (length == 0) return;

          unsigned size = 0;
          uint8_t flags = (uint8_t)buffer[size++];
          scanner->trivia = flags & 1;
          scanner->content = flags & 2;
          scanner->mismatch = flags & 4;
          scanner->pending = flags & 8;
          scanner->phase = (uint8_t)buffer[size++];
          memcpy(&scanner->brackets, buffer + size, sizeof(uint16_t));
          size += sizeof(uint16_t);
          memcpy(&scanner->column, buffer + size, sizeof(uint16_t));
          size += sizeof(uint16_t);
          memcpy(&scanner->alternate, buffer + size, sizeof(uint16_t));
          size += sizeof(uint16_t);
          scanner->depth = (uint8_t)buffer[size++];
          memcpy(scanner->modes, buffer + size, scanner->depth * sizeof(uint16_t));
          size += scanner->depth * sizeof(uint16_t);
          scanner->indent_depth = (uint8_t)buffer[size++];
          memcpy(scanner->indents, buffer + size, scanner->indent_depth * sizeof(uint16_t));
          size += scanner->indent_depth * sizeof(uint16_t);
          memcpy(scanner->alternates, buffer + size, scanner->indent_depth * sizeof(uint16_t));
        }

        unsigned tree_sitter_foo_external_scanner_serialize(void *payload, char *buffer) {
          return serialize(payload, buffer);
        }

        void tree_sitter_foo_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
          deserialize(payload, buffer, length);
        }

        static unsigned encode(int32_t character, uint8_t *bytes) {
          if (character < 0x80) {
            bytes[0] = (uint8_t)character;
            return 1;
          }

          if (character < 0x800) {
            bytes[0] = (uint8_t)(0xC0 | (character >> 6));
            bytes[1] = (uint8_t)(0x80 | (character & 0x3F));
            return 2;
          }

          if (character < 0x10000) {
            bytes[0] = (uint8_t)(0xE0 | (character >> 12));
            bytes[1] = (uint8_t)(0x80 | ((character >> 6) & 0x3F));
            bytes[2] = (uint8_t)(0x80 | (character & 0x3F));
            return 3;
          }

          bytes[0] = (uint8_t)(0xF0 | (character >> 18));
          bytes[1] = (uint8_t)(0x80 | ((character >> 12) & 0x3F));
          bytes[2] = (uint8_t)(0x80 | ((character >> 6) & 0x3F));
          bytes[3] = (uint8_t)(0x80 | (character & 0x3F));
          return 4;
        }

        #define PHASE_NONE 0
        #define PHASE_NEWLINE 1
        #define PHASE_LINE 2

        static bool space(int32_t character) {
          return (character >= 0x09 && character <= 0x0D)
            || character == 0x20
            || character == 0x85
            || character == 0xA0
            || character == 0x1680
            || (character >= 0x2000 && character <= 0x200A)
            || character == 0x2028
            || character == 0x2029
            || character == 0x202F
            || character == 0x205F
            || character == 0x3000;
        }

        static void measure(Text *text, int32_t character) {
          if (text->first < 0) text->first = character;
          text->last = character;
          if (!space(character)) text->blank = false;

          if (character == '\n') {
            text->newline = true;
            text->column = 0;
            text->alternate = 0;
          } else if (character == '\t') {
            text->column = text->column / 8 * 8 + 8;
            text->alternate++;
          } else if (character == '\f') {
            text->column = 0;
            text->alternate = 0;
          } else {
            text->column++;
            text->alternate++;
          }
        }

        static int32_t run(const Scanner *scanner, const Dfa *dfa, TSLexer *lexer, bool trivia, Text *result, bool *marked) {
          uint32_t state = 1;
          int32_t token = -1;
          bool advanced = false;
          bool moved = false;
          Text text = {scanner->column, scanner->alternate, true, false, -1, -1};

          while (!lexer->eof(lexer)) {
            int32_t character = lexer->lookahead;
            uint8_t bytes[4];
            unsigned length = encode(character, bytes);

            state = dfa->transitions[state * dfa->width + dfa->classes[bytes[0]]];

            if (advanced && dfa->accepts[state] >= 0) {
              token = dfa->accepts[state];
              *result = text;
              *marked = !trivia;
              moved = false;
              if (!trivia) lexer->mark_end(lexer);
            }

            for (unsigned i = 1; i < length && state != 0; i++) {
              state = dfa->transitions[state * dfa->width + dfa->classes[bytes[i]]];
            }

            if (state == 0) break;

            lexer->advance(lexer, false);
            measure(&text, character);
            advanced = true;
            moved = true;
          }

          if (advanced && state != 0 && lexer->eof(lexer) && dfa->ends[state] >= 0) {
            token = dfa->ends[state];
            *result = text;
            moved = false;
          }

          if (token >= 0 && !moved && (!trivia || TRIVIA[token])) {
            lexer->mark_end(lexer);
            *marked = true;
          }

          return token;
        }

        static uint16_t current(const Scanner *scanner) {
          return scanner->indent_depth == 0 ? 0 : scanner->indents[scanner->indent_depth - 1];
        }

        static bool consistent(const Scanner *scanner) {
          if (scanner->column > current(scanner)) {
            uint16_t outer = scanner->indent_depth == 0 ? 0 : scanner->alternates[scanner->indent_depth - 1];
            return scanner->alternate > outer;
          }

          if (scanner->column == 0) return scanner->alternate == 0;

          for (uint32_t i = 0; i < scanner->indent_depth; i++) {
            if (scanner->indents[i] == scanner->column) return scanner->alternates[i] == scanner->alternate;
          }

          return true;
        }

        static int32_t step(Scanner *scanner) {
          if (scanner->phase == PHASE_LINE) {
            while (scanner->column < current(scanner)) {
              uint16_t outer = scanner->indent_depth < 2 ? 0 : scanner->indents[scanner->indent_depth - 2];

              if (DEDENT >= 0 && outer < scanner->column) {
                scanner->indents[scanner->indent_depth - 1] = scanner->column;
                scanner->alternates[scanner->indent_depth - 1] = scanner->alternate;
                scanner->mismatch = true;
                break;
              }

              scanner->indent_depth--;

              if (DEDENT >= 0) return DEDENT;
            }

            scanner->phase = PHASE_NONE;

            if (!consistent(scanner)) return ERROR_SENTINEL;
          }

          if (scanner->mismatch) {
            scanner->mismatch = false;
            return ERROR_SENTINEL;
          }

          if (scanner->column > current(scanner) && scanner->indent_depth < MAX_INDENTS) {
            scanner->indents[scanner->indent_depth] = scanner->column;
            scanner->alternates[scanner->indent_depth] = scanner->alternate;
            scanner->indent_depth++;

            if (INDENT >= 0) return INDENT;
          }

          return -1;
        }

        static void track(Scanner *scanner, int32_t token, const Text *text) {
          if (TRIVIA[token]) {
            if (scanner->content && scanner->brackets == 0 && scanner->depth == 0 && text->blank && text->newline) {
              scanner->content = false;
              scanner->phase = PHASE_NEWLINE;
            }
          } else {
            if (!scanner->content) step(scanner);

            scanner->content = true;

            if (scanner->depth == 0) {
              if (text->last == '(' || text->last == '[' || text->last == '{') {
                scanner->brackets++;
              } else if ((text->first == ')' || text->first == ']' || text->first == '}') && scanner->brackets > 0) {
                scanner->brackets--;
              }
            }
          }

          scanner->column = text->column;
          scanner->alternate = text->alternate;
        }

        static bool finish(Scanner *scanner, TSLexer *lexer, const bool *valid_symbols, int32_t token, const Text *text) {
          track(scanner, token, text);

          if (ACTIONS[token] == -2 && scanner->depth > 0) {
            scanner->depth--;
          } else if (ACTIONS[token] >= 0 && scanner->depth < MAX_MODES) {
            scanner->modes[scanner->depth++] = (uint16_t)ACTIONS[token];
          }

          bool adjacent = !scanner->trivia;
          scanner->trivia = TRIVIA[token];

          int32_t contextual = CONTEXTUAL[token];

          int32_t candidates[] = {
            adjacent ? IMMEDIATE[token] : -1,
            adjacent && contextual >= 0 ? IMMEDIATE[contextual] : -1,
            token,
            contextual,
          };

          for (unsigned i = 0; i < 4; i++) {
            if (candidates[i] >= 0 && valid_symbols[candidates[i]]) {
              token = candidates[i];
              break;
            }
          }

          lexer->result_symbol = (TSSymbol)token;
          return true;
        }

        static bool scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
          Scanner *scanner = payload;
          bool recovering = valid_symbols[ERROR_SENTINEL];

          lexer->mark_end(lexer);

          if (!recovering && scanner->phase == PHASE_NEWLINE) {
            scanner->phase = PHASE_LINE;

            if (NEWLINE >= 0) {
              scanner->trivia = true;
              lexer->result_symbol = NEWLINE;
              return true;
            }
          }

          if (lexer->eof(lexer)) {
            if (recovering) return false;

            if (scanner->content) {
              scanner->content = false;
              scanner->phase = PHASE_NONE;

              if (NEWLINE >= 0) {
                lexer->result_symbol = NEWLINE;
                return true;
              }
            }

            while (scanner->indent_depth > 0) {
              scanner->indent_depth--;

              if (DEDENT >= 0) {
                lexer->result_symbol = DEDENT;
                return true;
              }
            }

            if (END_OF_FILE >= 0 && valid_symbols[END_OF_FILE]) {
              lexer->result_symbol = END_OF_FILE;
              return true;
            }

            return false;
          }

          const Dfa *dfa = &DFAS[scanner->depth == 0 ? 0 : scanner->modes[scanner->depth - 1]];
          Text text = {0, 0, true, false, -1, -1};

          bool pending = scanner->pending;
          scanner->pending = false;

          if (!recovering && !pending && !scanner->content) {
            Scanner next = *scanner;

            if (step(&next) >= 0) {
              bool marked = false;
              int32_t token = run(scanner, dfa, lexer, true, &text, &marked);

              if (token >= 0 && TRIVIA[token] && marked) return finish(scanner, lexer, valid_symbols, token, &text);

              if (token >= 0 && TRIVIA[token]) {
                scanner->pending = true;
                lexer->result_symbol = (TSSymbol)token;
                return true;
              }

              int32_t layout = step(scanner);
              scanner->trivia = layout == DEDENT;
              lexer->result_symbol = (TSSymbol)layout;
              return true;
            }
          }

          bool marked = false;
          int32_t token = run(scanner, dfa, lexer, false, &text, &marked);

          if (token < 0) return false;

          return finish(scanner, lexer, valid_symbols, token, &text);
        }

        bool tree_sitter_foo_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
          return scan(payload, lexer, valid_symbols);
        }
      "#},
    );
  }
}
