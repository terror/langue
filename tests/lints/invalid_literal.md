# invalid_literal

## Invalid

```langue
grammar foo; Bar = '';
//                 ^^ error[invalid_literal]: empty literal
```

```langue
grammar foo; Bar = 'baz' '\baz' 'baz';
//                       ^^^^^^ error[invalid_literal]: literal `'\baz'` is equivalent to `'baz'`
```
