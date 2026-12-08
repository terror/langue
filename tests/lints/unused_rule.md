# unused_rule

## Entry

```langue
grammar foo;
Bar = 'baz';
// warning[unused_rule]: unused rule `Bar`
Qux @entry = 'quux';
```

## Reachable

```langue
grammar foo; Bar = Baz; Baz = Qux; Qux = 'quux';
```

## Unreachable

```langue
grammar foo;
Bar = 'baz';
Qux = 'quux';
// warning[unused_rule]: unused rule `Qux`
```
