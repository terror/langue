langue can help language models write programs in your language: it can constrain their output to the grammar, generate example programs, and give coding agents tools for checking and navigating code.

## GBNF

```sh
langue generate gbnf calc.langue
```

This prints a [GBNF](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md) grammar, the format llama.cpp and compatible runtimes use to constrain sampling, so a model can only produce text the grammar accepts:

```sh
langue generate gbnf calc.langue > calc.gbnf
llama-cli --model model.gguf --grammar-file calc.gbnf
```

Rules become `r-` rules and tokens become `t-` rules. Trivia, like whitespace and comments, is allowed between tokens. Keywords are removed from the tokens that would otherwise match them, so a name can't be `if` when `if` is a keyword.

GBNF has no lexer, so the exported grammar can be looser than langue's:

- Two tokens can be generated next to each other even when langue's longest match would lex them as one token. Check generated text with `langue parse` or the MCP `check` tool.
- Grammars with lexer modes can't be exported.
- Token regexes can't use anchors, word boundaries, lazy repetitions or non-Unicode classes.

## Sampling

```sh
langue sample calc.langue --count 10 --seed 1
```

This prints random programs from the grammar, one per line, which is useful for few-shot examples, fuzzing and tests. Every program is checked with the parser, and the command fails if it can't find enough programs that parse. `--depth` bounds how deeply rules nest, and `--seed` makes the output reproducible.

## MCP

```sh
langue mcp calc.langue
```

This runs a [Model Context Protocol](https://modelcontextprotocol.io) server over standard input and output, with these tools:

| Tool | Result |
| --- | --- |
| `check` | Syntax and name binding diagnostics |
| `complete_at` | The tokens and names that can appear at a byte offset |
| `describe_language` | The grammar, its rules, tokens, literals and binding kinds |
| `format` | The formatted text, or diagnostics if it doesn't parse |
| `grep` | The matches of a pattern, with the ranges of its metavariables |
| `parse` | The syntax tree, with node kinds, byte ranges and token text, and syntax errors |
| `reduce` | A smaller text that still has a diagnostic with a given message, or still matches a pattern |
| `resolve` | The definition of the name at a byte offset and its references |
| `rewrite` | The text with each match of a pattern replaced, as with `langue rewrite` |
| `sample` | Random programs that parse |

Results are structured JSON, and offsets and ranges are in bytes.

### Claude Code

Add the server to a project:

```sh
claude mcp add --scope project calc -- langue mcp calc.langue
```

This writes `.mcp.json`, which can also be written by hand:

```json
{
  "mcpServers": {
    "calc": {
      "command": "langue",
      "args": ["mcp", "calc.langue"]
    }
  }
}
```

The grammar path is relative to the directory Claude Code is started in.
