# shadowed_token

## Shadowed

```langue
grammar foo; token bar = /baz/; Qux = bar | 'baz' 'quux';
//                 ^^^ warning[shadowed_token]: token `bar` is shadowed by literals
// help: literals come before tokens, so this token never matches; use the literals instead, or mark the token `@contextual`
```

```langue
grammar foo; token bar = /baz|qux/; Quux = bar | 'baz' 'qux';
//                 ^^^ warning[shadowed_token]: token `bar` is shadowed by literals
// help: literals come before tokens, so this token never matches; use the literals instead, or mark the token `@contextual`
```

## Unshadowed

```langue
grammar foo; token bar = /baz|qux/; Quux = bar | 'baz' 'quux';
```

```langue
grammar foo; token bar = /baz+/; Qux = bar | 'baz' 'quux';
```

```langue
grammar foo; token bar = /baz/ @contextual; Qux = bar | 'baz' 'quux';
```

```langue
grammar foo; mode qux; token bar = /baz/ @mode(qux); Quux = bar | 'baz' 'corge';
```
