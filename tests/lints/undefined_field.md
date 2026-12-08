# undefined_field

## Defined

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = corge:baz @ref(bar) Grault; Grault = baz @ref(bar, in: corge) baz @def(bar, scope: corge);
```

## Undefined

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @ref(bar, in: corge);
//                                                                          ^^^^^ error[undefined_field]: undefined field `corge`
```
