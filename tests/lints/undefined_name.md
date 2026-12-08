# undefined_name

## Eof

```langue
grammar foo; Bar = 'baz' eof;
```

## Undefined

```langue
grammar foo; Bar = baz;
//                 ^^^ error[undefined_name]: undefined rule or token `baz`
// help: define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`
```
