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
- `langue test` checks fixtures and prints nothing when they pass, and `langue test --bless` fills in their expected output. See [Testing](/docs/testing).
- `langue sample` prints random programs that parse, which shows what a grammar accepts.
- Parse errors name the kind of token they found, which shows how the lexer split the input.

See [Command line](/docs/command-line) for details, and [Agent tooling](/docs/agent-tooling) for helping agents write programs in a finished language with `langue mcp`, `langue sample` and GBNF.

## Evaluating the skill

`just eval` measures how well an agent writes grammars with the skill. Each directory in [`evals`](https://github.com/terror/langue/tree/master/evals) is a task with a `prompt.md` describing a language, `valid` inputs the grammar must parse, `invalid` inputs it must reject, and a `reference.langue` solution that the test suite checks against those inputs.

For each task, `bin/eval` runs Claude Code headless in an empty temporary directory with the langue plugin loaded, gives it the prompt, and lets it run `langue` and edit files there. The tasks run in parallel. It then grades the `grammar.langue` the agent wrote and prints a line per task:

- `check`: whether `langue check` passed.
- `diagnostics`: how many warnings remain.
- `valid` and `invalid`: how many inputs were parsed and rejected correctly.
- `checks`: how many times the agent ran `langue check`.
- `skill`: how many times the agent loaded the skill.
- `turns` and `cost`: from Claude Code.

The transcripts and grammars are kept in a temporary directory, printed at the end.

Run a subset of tasks with `just eval sexp query`. Runs use Haiku with a budget of one dollar per task by default. Set `MODEL` and `BUDGET` to change them, such as `MODEL=sonnet just eval`. Running Haiku a few times is a cheap way to see whether a change to the skill helps; results vary from run to run, so compare several. The script needs `claude` and `jq`.
