langue ships a skill that teaches coding agents to write and test grammars. It covers the workflow of checking a grammar, parsing and formatting samples, and fixing common problems, along with a grammar reference.

## Claude Code

Add the langue marketplace and install the plugin:

```text
/plugin marketplace add terror/langue
/plugin install langue@langue
```

Claude uses the skill when you ask it to write or fix a grammar. Run it directly with `/langue:langue`.

## Other agents

The skill is Markdown in [`plugins/langue/skills/langue`](https://github.com/terror/langue/tree/master/plugins/langue/skills/langue). Copy that directory to wherever your agent reads skills from, such as `.claude/skills/langue` in a project.

## Output for tools

The command line is built to be driven by tools as well as people:

- `langue check --format json` prints diagnostics as JSON, each with a stable `code` and often a `help` that suggests a fix.
- `langue parse` exits with status 1 when the input has syntax errors. `langue parse --format json` and `langue format --format json` print their results and diagnostics as JSON.
- `langue test` checks fixtures and prints nothing when they pass. See [Testing](/docs/testing).
- Parse errors name the kind of token they found, which shows how the lexer split the input.

See [Command line](/docs/command-line) for details.
