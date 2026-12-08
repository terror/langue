# inconsistent_label_fields

## Different fields

```langue
grammar foo; token bar = /baz/; Qux = Quux: corge:bar | Quux: 'garply' grault:bar;
//                                                      ^^^^ error[inconsistent_label_fields]: alternatives labeled `Quux` must have the same fields
```

## Same fields

```langue
grammar foo; token bar = /baz/; Qux = Quux: corge:bar | Quux: 'grault' (corge:bar)* | Garply: 'waldo';
```
