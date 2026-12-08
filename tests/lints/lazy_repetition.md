# lazy_repetition

## Greedy

```langue
grammar foo; token bar = /baz+/; Qux = bar;
```

## Lazy

```langue
grammar foo; token bar = /baz+?/; Qux = bar;
//                       ^^^^^^^ warning[lazy_repetition]: lazy quantifier has no effect because tokens match the longest text
```

```langue
grammar foo; token bar = /(baz+?)+/; Qux = bar;
//                       ^^^^^^^^^^ warning[lazy_repetition]: lazy quantifier has no effect because tokens match the longest text
```
