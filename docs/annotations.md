Annotations attach meaning to a grammar without changing what it parses. Each starts with `@` and follows the token, rule, element or alternative it applies to.

## Syntax

An annotation is `@` and a name, optionally followed by arguments in parentheses. Nothing may come between `@`, the name and `(`, so `x* @greedy (y)` is `x* @greedy` followed by the group `(y)`. Arguments are names or numbers, and some accept several separated by `|`. This excerpt is from the grammar of langue itself:

```langue
token number = /[0-9]+/ @highlight(number);

Rule @scope =
  name:name @def(type, outer) annotations:Annotation* '='
  '|'? Alternative ('|' Alternative)* ';';

Primary =
  | Reference: name @ref(type | variable)
  | Literal: literal
  | Group: '(' '|'? Alternative ('|' Alternative)* ')';
```

Using an annotation on the wrong target, or with the wrong arguments, is reported by `langue check`.

## Reference

| Annotation | Applies to | Arguments |
| --- | --- | --- |
| `@def` | Item | A kind, and optionally `outer` or `members` |
| `@ref` | Item | Kinds separated by `|`, and optionally `member` |
| `@scope` | Rule | None |
| `@type` | Item | None |
| `@import` | Item | None |
| `@export` | Kind | None |
| `@builtin` | Kind | Names separated by `|` |
| `@unused` | Kind | None |
| `@highlight` | Token | A highlight name |
| `@contextual` | Token | None |
| `@mode` | Token | Modes separated by `|` |
| `@push` | Token | A mode |
| `@pop` | Token | None |
| `@inject` | Token or mode | A language name |
| `@immediate` | Item | None |
| `@prec` | Alternative | A precedence and `left`, `right`, `prefix` or `postfix` |
| `@entry` | Rule | None |
| `@inline` | Rule | None |
| `@greedy` | Repetition | None |

## Tokens

- `@highlight(name)` sets the semantic highlight of a token, such as `string`, `number` or `comment`. Without it, trivia whose name contains `comment` is highlighted as `comment`. Literals made of letters, digits and underscores are highlighted as `keyword`, and other literals as `operator`.
- `@contextual` lets literals that match the token's pattern be used as that token where a literal isn't expected, so keywords can also be names.
- `@mode`, `@push` and `@pop` control lexer modes. See [Modes](/docs/modes).

## Rules

- `@entry` marks the rule parsing starts from. Without it, parsing starts from the first rule.
- `@inline` stops a rule from producing a node of its own.
- `@scope` makes a rule's node a scope for names. See [Name resolution](/docs/name-resolution).

## Elements and alternatives

- `@prec` gives an alternative a precedence and associativity. See [Precedence](/docs/precedence).
- `@greedy` on a repetition repeats for as long as the input matches, silencing the error for an ambiguous repetition.

## Name resolution

`@def`, `@ref`, `@scope`, `@builtin`, `@import` and `@export` tell the language server how names bind. They power go to definition, references, rename and completion. `@unused` warns about definitions of a kind that are never referenced. See [Name resolution](/docs/name-resolution).
