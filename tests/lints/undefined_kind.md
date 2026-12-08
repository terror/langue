# undefined_kind

## Defined

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar) baz @ref(bar | bar);
```

## Undefined

```langue
grammar foo; token bar = /baz/; Qux = bar @ref(quux);
//                                             ^^^^ error[undefined_kind]: undefined kind `quux`
// help: declare it, such as `kind quux: sequential;` or `kind quux: hoisted;`
```
