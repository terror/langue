# duplicate_operator

## Higher precedence

```langue
grammar foo; Bar = Baz: Bar '!' @prec(1, postfix) | Qux: Bar '!' @prec(2, postfix) | Corge: 'quux';
```

## Shadowed

```langue
grammar foo; Bar = Baz: Bar '!' @prec(1, postfix) | Qux: Bar '!' @prec(1, postfix) | Corge: 'quux';
//                 ^^^^^^^^^^^^ label: shadowing operator
//                                                  ^^^^^^^^^^^^ error[duplicate_operator]: operator can never match
```

```langue
grammar foo; Bar = Baz: '-' Bar @prec(2, prefix) | Qux: '-' Bar @prec(1, prefix) | Corge: 'quux';
//                 ^^^^^^^^^^^^ label: shadowing operator
//                                                 ^^^^^^^^^^^^ error[duplicate_operator]: operator can never match
```
