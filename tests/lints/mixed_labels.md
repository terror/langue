# mixed_labels

## Mixed

```langue
grammar foo; Bar = Baz: 'qux' | 'quux';
//           ^^^ warning[mixed_labels]: rule `Bar` mixes labeled and unlabeled alternatives
```

## Labeled

```langue
grammar foo; Bar = Baz: 'qux' | Quux: 'quux';
```

## Inline

```langue
grammar foo; Bar @inline = Baz: 'qux' | 'quux';
```
