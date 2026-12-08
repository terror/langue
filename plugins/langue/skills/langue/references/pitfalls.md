# Pitfalls

Each section describes a symptom, its cause and the fix.

## A token is lexed as the wrong token

```text
error@32..33: expected one of `integer`, `string`, found `key` `1`
```

The lexer runs before the parser and doesn't know what the parser expects. It takes the longest match, and on a tie a literal beats a token and an earlier token beats a later one. Here `key` was declared before `integer` and matches digits too, so `1` is always a `key`. `langue check` warns with `token_order` when an earlier token matches everything a later one does.

Declare the more specific token first:

```langue
token integer = /[0-9]+/;
token key = /[A-Za-z0-9_-]+/;
```

If both are needed in the same place, accept both in the rule, such as `Key = key | integer;`.

## A keyword can't be used as a name

Literals beat tokens, so with a literal `'true'` in the grammar, `true` is never a `name`. Mark the token `@contextual` so that literals matching it are accepted wherever the token is expected:

```langue
token name = /[a-z]+/ @contextual;
```

`langue check` warns with `shadowed_token` when every string a token matches is a literal.

## Keywords are case-insensitive

Literals are case-sensitive. Declare a token for each keyword before the identifier token, so it wins the tie:

```langue
token select = /(?i)select/ @highlight(keyword);
token from = /(?i)from/ @highlight(keyword);
token name = /[A-Za-z_][A-Za-z0-9_]*/;
```

## `left_recursion`

A rule can't begin with itself. For lists, use repetition:

```langue
List = Item (',' Item)*;
```

For operators, use one alternative per operator, labeled and marked with `@prec`. See the grammar reference for the forms.

## `ambiguous_alternatives`

The parser picks an alternative by looking ahead at tokens, and the message shows a sequence of tokens that both alternatives can begin with. Merge the shared beginning, and move what differs into a rule of its own if each case needs a node:

```langue
Statement = name Tail ';';
Tail = Call: '(' ')' | Assign: '=' Expr;
```

Inside a group, `Name:` names a field rather than a node, so labels only work on the alternatives of a rule. `langue check` warns about this with `capitalized_field`.

Alternatives that differ only after a long shared prefix, or that can match the same text, must be merged or removed.

## `ambiguous_repetition`

```text
error[ambiguous_repetition]: ambiguous `?`: matching and skipping can both begin with `newline end of file`
```

After a `?`, `*` or `+`, the next tokens could continue the repetition or come after it. Usually an optional element is also accepted by an enclosing rule, such as a section header with `newline?` inside a file that is a list of lines, where a line can be a bare `newline`. Remove the optional element. If the repetition should always continue while it can, add `@greedy` after it:

```langue
Block = Statement* @greedy;
```

## Newlines are significant

Make the newline a token rather than trivia, and keep other whitespace as trivia:

```langue
token newline = /\n/;
trivia whitespace = /[ \t]+/;
```

Then let one rule own each newline. Making a file a list of lines separated by newlines, where a line may be empty, avoids most ambiguity:

```langue
File = Line? (newline Line?)*;
Line @inline = Pair | Section;
```

## The last line fails to parse without a newline

```text
error: expected `newline`, found end of file
```

Files often end without a newline. A rule such as `Line = Pair newline;` requires one after every line, including the last. Separate lines with newlines instead, as above, or make the token that ends a line optional, such as `end?` for a token that pops a mode. Adding `Last?` after `Line*` for the final line is usually ambiguous. Inputs in a test suite always end with a newline, so check a file without one with `langue parse`.

## Text after a delimiter belongs to a different language

Use a mode, such as a value that runs to the end of the line after `=`. Literals can't take annotations, so the token that enters the mode must be a named token:

```langue
token equals = /=/ @push(value);
token text = /[^ \t\n][^\n]*/ @mode(value);
token end = /\n/ @mode(value) @pop;
trivia whitespace = /[ \t]+/ @mode(default | value);
```

Make the token that leaves the mode optional at the end of a line, such as `Pair = key equals text? end?;`, so the last line of a file needs no newline.

Trivia is only matched in the modes it lists, and only in `default` without `@mode`.

## Two-character brackets conflict with nested brackets

A literal `'[['` is lexed wherever `[[` appears, including in nested arrays like `[[1, 2]]`. Use two literals instead, such as `'[' '[' key:Key ']' ']'`.

## `duplicate_definition` for a label

Labels share names with rules and tokens. Rename the label, such as `Reference: name` instead of `Column: name` when there is a rule `Column`.

## A node wraps a single child

Helper rules that only choose between other rules produce a node of their own. Mark them `@inline`:

```langue
Simple @inline = bare | string | integer;
```

## Formatting doesn't add spaces

The formatter only changes whitespace trivia: it keeps line breaks, turns other whitespace into a single space, keeps at most one blank line and indents lines inside brackets and blocks. It never inserts whitespace between tokens that touch, so `a=1` stays as it is.
