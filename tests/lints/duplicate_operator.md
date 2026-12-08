# duplicate_operator

## Higher precedence

```langue
grammar foo; Bar = Baz: Bar '!' @prec(1, postfix) | Qux: Bar '!' @prec(2, postfix) | 'quux';
```

## Shadowed

```langue
grammar foo; Bar = Baz: Bar '!' @prec(1, postfix) | Qux: Bar '!' @prec(1, postfix) | 'quux';
//                 ^^^^^^^^^^^^ label: shadowing operator
//                                                  ^^^^^^^^^^^^ error[duplicate_operator]: operator can never match
```

```langue
grammar foo; Bar = Baz: '-' Bar @prec(2, prefix) | Qux: '-' Bar @prec(1, prefix) | 'quux';
//                 ^^^^^^^^^^^^ label: shadowing operator
//                                                 ^^^^^^^^^^^^ error[duplicate_operator]: operator can never match
```
