# Grammar reference

## File layout

```langue
grammar strings;

mode string;

kind function: hoisted @builtin(print);

token quote = /"/ @push(string);
token end = /"/ @mode(string) @pop;
token text = /[^"]+/ @mode(string);
token name = /[a-z]+/;
trivia whitespace = /\s+/;

File = Item*;
Item @inline = Function | Call;
Function @scope = 'fn' name:name @def(function, outer) '{' body:Item* '}';
Call = callee:name @ref(function) '(' String? ')' ';';
String = quote text? end;
```

A grammar starts with `grammar` and a name, followed by declarations in any order:

| Declaration | Meaning |
| --- | --- |
| `import 'file.langue';` | Adds the declarations and rules of another grammar file, relative to this one. |
| `language css = 'css.langue';` | Names the grammar for `@inject(css)`, relative to this file, so the language server highlights injected text with it. |
| `mode name;` | A lexer mode. `default` always exists. |
| `kind name: hoisted;` | A kind of name for name resolution. `hoisted` definitions are visible everywhere in their scope, `sequential` ones only after the definition. |
| `token name = /regex/;` | A token, matched with a Rust regular expression. |
| `trivia name = /regex/;` | A token that may appear anywhere and is ignored by rules, such as whitespace and comments. It is kept in the tree. |
| `layout name: indent;` | An empty token produced from indentation: `indent`, `dedent` or `newline`. Lines continue inside brackets. `indent` and `dedent` are declared together. |
| `Name = ...;` | A rule. Each rule becomes a node in the syntax tree. |

Comments start with `//`.

## Rules

| Element | Meaning |
| --- | --- |
| `Name` | A rule or a token |
| `'text'` | A literal. Escape `'` and `\` with `\`. Literals can't be empty. |
| `( ... )` | A group |
| `a \| b` | Either `a` or `b` |
| `x?` | Optional |
| `x*` | Zero or more |
| `x+` | One or more |
| `field:x` | A field, which becomes an accessor in the Rust API |
| `Label: ...` | At the start of an alternative, the node the alternative produces |

A rule may start with `|`. Alternatives with the same label must have the same fields. Labels, rules and tokens share one namespace.

## Lexing

The lexer splits text into tokens before parsing. At each position it takes the longest match among literals, tokens and trivia in the current mode. On a tie, a literal beats a token, and an earlier token beats a later one. The parser never changes how text is lexed, except that a token marked `@contextual` also accepts literals that match its pattern where the literal isn't expected.

## Annotations

Annotations follow what they apply to. Arguments are names or numbers, and some take several separated by `|`.

| Annotation | Applies to | Meaning |
| --- | --- | --- |
| `@highlight(name)` | Token | Semantic highlight, such as `string`, `number`, `comment` or `keyword` |
| `@contextual` | Token | Literals that match the token can be used as it, so keywords can be names |
| `@mode(a \| b)` | Token | Modes the token is matched in. Without it, only `default` |
| `@push(mode)` | Token | Enter a mode after the token |
| `@pop` | Token | Return to the previous mode after the token |
| `@inject(language)` | Token or mode | The token's text, or the text lexed in the mode, is in another language |
| `@entry` | Rule | Start parsing here instead of the first rule |
| `@inline` | Rule | Add the rule's children to its parent instead of making a node |
| `@scope` | Rule | The rule's node is a scope for names |
| `@prec(n, left)` | Alternative | Precedence and associativity: `left`, `right`, `prefix` or `postfix` |
| `@greedy` | Repetition | Keep matching while the input matches, which accepts an ambiguous `?`, `*` or `+` |
| `@immediate` | Item | The token or literal only matches with no trivia before it, so `'[' '[' @immediate` matches `[[` but not `[ [` |
| `@def(kind)` | Item | A definition. `@def(kind, outer)` adds it to the enclosing scope. `@def(kind, members)` does too, and makes the rule's scope its members |
| `@ref(a \| b)` | Item | A reference to a name of one of the kinds. `@ref(a \| b, member)` looks the name up among the members of what precedes it in the rule |
| `@import` | Item | A path to another file whose exported names are visible |
| `@builtin(a \| b)` | Kind | Names that are always defined |
| `@export` | Kind | Definitions are visible from other files |
| `@unused` | Kind | Warn about definitions that are never referenced |

## Precedence

Rules can't be left-recursive, except for alternatives with `@prec`, which must be labeled. Higher numbers bind more tightly. The associativity fixes the form of the alternative, where `Expr` is the rule itself:

| Associativity | Form |
| --- | --- |
| `left`, `right` | `Expr operator Expr` |
| `prefix` | `operator Expr` |
| `postfix` | `Expr operator` |

The operator can be several elements, so a call is `Call: callee:Expr '(' args:Args? ')' @prec(9, postfix)`.

## Members

For paths such as `math::trig::sin` or `color::red`, define the container with `members` and resolve each part after the first with `member`, as a postfix alternative:

```langue
grammar paths;

kind function: hoisted;
kind namespace: hoisted;
kind variant: hoisted;

token name = /[a-z]+/;
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/;

File = Item*;
Item @inline = Namespace | Enum | Function | Print;
Namespace @scope = 'namespace' name:name @def(namespace, members) '{' Item* '}';
Enum @scope = 'enum' name:name @def(namespace, members) '{' name @def(variant) (',' name @def(variant))* '}';
Function @scope = 'fn' name:name @def(function, outer) '(' ')' ';';
Print = 'print' value:Expr ';';

Expr =
  | Name: name @ref(function | namespace)
  | Path: target:Expr '::' member:name @ref(function | namespace | variant, member) @prec(1, postfix);
```

The `@scope` on `Namespace` keeps its items out of the enclosing scope, so outside it they can only be reached through a path. Put `members` on the container's own name, not on the items inside it. A member that doesn't exist is an error only when what precedes it has members.

## Commands

| Command | Use |
| --- | --- |
| `langue check foo.langue` | Report grammar errors. `--format json` prints them as JSON. |
| `langue parse foo.langue input` | Print the syntax tree. Exits with status 1 on syntax errors. `--format json` prints the tree and errors as JSON. |
| `langue format foo.langue input` | Print the formatted input. `--format json` prints it and any errors as JSON. |
| `langue test foo.langue tests/*.md` | Run Markdown test suites and `.test` fixture files. `--bless` rewrites their expected blocks with the actual output. |
| `langue sample foo.langue` | Print random programs that parse without errors. `--count`, `--depth` and `--seed` control them. |
| `langue mcp foo.langue` | Run an MCP server with tools to check, parse, format and sample programs. |
| `langue new name` | Create a Rust project for a new language. |
| `langue serve foo.langue` | Run a language server over standard input and output. |
| `langue generate rust foo.langue` | Print a typed Rust API. Other backends are `tree-sitter`, `lark`, `gbnf`, `textmate` and `language-configuration`. |
| `langue package vscode foo.langue` | Write a VS Code extension. |

`parse` and `format` read standard input when the input is left out.
