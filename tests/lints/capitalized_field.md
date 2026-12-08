# capitalized_field

## Capitalized

```langue
grammar foo; Bar = 'baz' (Qux: 'quux' | 'corge');
//                        ^^^ warning[capitalized_field]: field `Qux` is capitalized like a label
// help: only alternatives of a rule can be labeled, so inside a group this names a field; move the alternatives into a rule of their own, such as `Tail = Call: '(' ')' | Assign: '=' Expr;`, or write the field in lowercase
```

## Lowercase

```langue
grammar foo; Bar = Baz: qux:'quux';
```
