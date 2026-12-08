# nullable_repetition

## Nullable operand

```langue
grammar foo; Bar = ('baz'?)*;
//                         ^ error[nullable_repetition]: repeated expression can match empty input
// help: make the repeated expression match at least one token, such as `x*` instead of `(x?)*`
```

## Nullable rule

```langue
grammar foo; Bar = Baz+; Baz = 'qux'?;
//                    ^ error[nullable_repetition]: repeated expression can match empty input
// help: make the repeated expression match at least one token, such as `x*` instead of `(x?)*`
//                             ^^^^^^ error[ambiguous_repetition]: ambiguous `?`: matching and skipping can both begin with `'qux' end of file`
// help: add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `'qux' end of file`
```
