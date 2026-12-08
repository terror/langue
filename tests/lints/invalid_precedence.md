# invalid_precedence

## Duplicate

```langue
grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) @prec(2, right) | Quux: 'qux';
//                                                  ^^^^ error[invalid_precedence]: duplicate `@prec` annotation
```

## Invalid form

```langue
grammar foo; Bar = Baz: '+' Bar @prec(1, left) | Quux: 'qux';
//                               ^^^^ error[invalid_precedence]: `left` operator must have the form `Bar operator Bar`
```

```langue
grammar foo; Bar = Baz: Bar '!' @prec(1, prefix) | Quux: 'qux';
//                               ^^^^ error[invalid_precedence]: `prefix` operator must have the form `operator Bar`
```

```langue
grammar foo; Bar = Baz: '-' Bar @prec(1, postfix) | Quux: 'qux';
//                               ^^^^ error[invalid_precedence]: `postfix` operator must have the form `Bar operator`
```

## Unlabeled

```langue
grammar foo; Bar = Bar '+' Bar @prec(1, left) | 'baz';
//                              ^^^^ error[invalid_precedence]: `@prec` alternative must be labeled
```

## Valid

```langue
grammar foo; Bar = Baz: Bar '+' Bar @prec(1, left) | Qux: '-' Bar @prec(2, prefix) | Quux: Bar '!' @prec(3, postfix) | Corge: 'grault';
```
