A grammar is a file, usually ending in `.langue`, that describes the tokens and the syntax of a language. This grammar describes a small calculator:

```langue
grammar calc;

kind variable: sequential;

token number = /[0-9]+/ @highlight(number);
token name = /[a-z]+/;
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/ @highlight(comment);

Program = Statement*;

Statement = 'let' name:name @def(variable) '=' value:Expr ';';

Expr =
  | Number: number
  | Variable: name @ref(variable)
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix);
```

## Header

Every grammar starts with `grammar` and a name.

## Tokens and trivia

`token` defines a token with a regular expression. `trivia` defines a token that may appear anywhere between other tokens, such as whitespace and comments. Trivia is kept in the syntax tree but ignored by rules.

Literals in rules, such as `'let'` and `'+'`, are tokens too. They don't need a definition.

## Lexing

At each position, the lexer picks the token or literal that matches the most text. A regex matches as much text as it can, too, so `/=|==/` matches all of `==` rather than stopping at `=`.

When several match the same text:

1. A literal wins over a token.
2. Otherwise, the token defined first wins.

With `token name = /[a-z]+/` and the literal `'let'`, `let` is the literal and `letter` is a `name`.

Since a regex always matches as much text as it can, lazy quantifiers such as `*?` and `+?` have no effect, and `langue check` warns about them. To end a token at a delimiter, keep the delimiter out of the repetition instead. A block comment is `/\/\*([^*]|\*+[^*\/])*\*+\//`, not `/\/\*(?s:.)*?\*\//`.

A token whose pattern overlaps another's must come first if it should win. In this grammar, `12` is always a `key` and never an `integer`:

```langue
token key = /[a-z0-9]+/;
token integer = /[0-9]+/;
```

Parse errors name the token they found, which shows how the text was split:

```text
error@0..2: expected `integer`, found `key` `12`
```

`langue parse` shows every token, and `langue check` warns about a token that never matches because an earlier token matches the same text.

Since literals come first, a keyword can't be used where a token is expected. Mark the token `@contextual` to allow it, as described in [Annotations](/docs/annotations).

### Exports

Tree-sitter picks tokens the same way. Lark and TextMate use backtracking regex engines, which take the first alternative that matches rather than the longest. `langue generate lark` and `langue generate textmate` refuse a token whose regex would match less text there, such as `/=|==/`. Reorder the regex so that the first match is the longest, such as `/==?/`.

## Rules

A rule has a name, `=`, and a sequence of elements. Each rule becomes a node in the syntax tree, named after the rule.

| Element | Meaning |
| --- | --- |
| `Name` | A rule or a token |
| `'text'` | A literal |
| `( ... )` | A group |
| `a \| b` | Either `a` or `b` |
| `x?` | Optional |
| `x*` | Zero or more |
| `x+` | One or more |

The first rule is where parsing starts. Mark another rule with `@entry` to start there instead.

## Labels

A label before an alternative names the node that alternative produces. In the calculator, `1 + 2 * 3` produces a `Binary` node rather than an `Expr` node:

```text
Binary@8..17
  Number@8..9
    number@8..9 "1"
  '+'@10..11 "+"
  ...
```

Alternatives with the same label must have the same fields. Labels share names with rules and tokens, so a label can't have the name of a rule or token.

A label before an element, such as `lhs:Expr`, names a field. Fields become accessors in the [Rust API](/docs/rust-api).

## Inline rules

A rule marked `@inline` doesn't produce a node of its own. Its children are added to the parent instead:

```langue
Item @inline = Function | Let | Call;
```

## Comments

Comments in a grammar start with `//` and run to the end of the line.

## Checking a grammar

`langue check` reports errors in a grammar, such as undefined names, left recursion, ambiguous alternatives and misplaced annotations:

```sh
langue check calc.langue
```

Each problem is reported with the name of the check that found it, which stays the same between versions:

```text
error[left_recursion]: rule `Expr` is left-recursive
```
