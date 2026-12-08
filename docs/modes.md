Some languages tokenize text differently depending on context, such as the inside of a string. Modes give the lexer that context.

```langue
grammar strings;

mode string;

token quote = /"/ @push(string);
token end = /"/ @mode(string) @pop;
token text = /[^"{]+/ @mode(string);
token open = /\{/ @mode(string) @push(default);
token close = /\}/ @pop;
token name = /[a-z]+/;
trivia whitespace = /\s+/;

File = String*;
String = quote parts:Part* end;
Part = Text: text | Interpolation: open name close;
```

## Declaring modes

`mode` declares a mode. The lexer starts in a mode called `default`, which is always defined.

## Choosing modes for tokens

A token is matched only in the modes listed by `@mode`. A token without `@mode` is matched only in `default`. This includes trivia, so whitespace is part of the text in other modes unless the whitespace trivia lists them, as in `@mode(default | string)`.

## Changing modes

The lexer keeps a stack of modes:

- `@push(mode)` enters a mode after the token.
- `@pop` returns to the previous mode after the token.

In the grammar above, `"` enters `string`, where whitespace is part of the text rather than trivia. `{` returns to `default` for an interpolation, and `}` goes back to the string:

```text
String@0..9
  quote@0..1 "\""
  Text@1..3
    text@1..3 "a "
  Interpolation@3..6
    open@3..4 "{"
    name@4..5 "b"
    close@5..6 "}"
  Text@6..8
    text@6..8 " c"
  end@8..9 "\""
```
