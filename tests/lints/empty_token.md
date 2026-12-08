# empty_token

## Empty

```langue
grammar foo; token bar = /[a-z]*/; Baz = bar;
//                       ^^^^^^^^ warning[empty_token]: regex can match empty input
```
