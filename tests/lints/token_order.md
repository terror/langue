# token_order

## Reachable

```langue
grammar foo; token bar = /[0-9]+/; token baz = /[a-z0-9]+/; Qux = bar baz;
```

```langue
grammar foo; token bar = /[0-9]+/; token baz = /[a-z]+/; Qux = bar baz;
```

```langue
grammar foo; token bar = /[a-z0-9]+/; token baz = /-?[0-9]+/; Qux = bar baz;
```

## Unreachable

```langue
grammar foo; token bar = /[a-z0-9]+/; token baz = /[0-9]+/; Qux = bar baz;
//                 ^^^ label: earlier token
//                                          ^^^ warning[token_order]: token `baz` never matches, because earlier token `bar` matches the same text, such as `0`
// help: when tokens match text of the same length, the one declared first wins; declare `baz` before `bar`, or remove it
```

```langue
grammar foo; token bar = /[a-z]+/; token baz = /[a-z]+/; Qux = bar baz;
//                 ^^^ label: earlier token
//                                       ^^^ warning[token_order]: token `baz` never matches, because earlier token `bar` matches the same text, such as `a`
// help: when tokens match text of the same length, the one declared first wins; declare `baz` before `bar`, or remove it
```
