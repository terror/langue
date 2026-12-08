# invalid_annotation_arguments

## Invalid

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar, inner);
//                                                             ^^^ error[invalid_annotation_arguments]: `@def` expects a kind and optionally `outer`, `members`, `rebind` or `scope: field`
```

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar | bar);
//                                                             ^^^ error[invalid_annotation_arguments]: `@def` expects a kind and optionally `outer`, `members`, `rebind` or `scope: field`
```

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @ref(bar, bar);
//                                                             ^^^ error[invalid_annotation_arguments]: `@ref` expects kinds separated by `|` and optionally `member` or `in: field`
```

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @ref(bar, of: baz);
//                                                             ^^^ error[invalid_annotation_arguments]: `@ref` expects kinds separated by `|` and optionally `member` or `in: field`
```

```langue
grammar foo; token bar = /baz/ @highlight(qux | quux);
//                              ^^^^^^^^^ error[invalid_annotation_arguments]: `@highlight` expects a highlight name
```

```langue
grammar foo; Bar @scope(baz) = 'qux';
//                ^^^^^ error[invalid_annotation_arguments]: `@scope` takes no arguments
```

```langue
grammar foo; kind bar: hoisted @export(baz);
//                              ^^^^^^ error[invalid_annotation_arguments]: `@export` takes no arguments
```

```langue
grammar foo; kind bar: hoisted @unused(baz);
//                              ^^^^^^ error[invalid_annotation_arguments]: `@unused` takes no arguments
```

```langue
grammar foo; Bar @entry(baz) = 'qux';
//                ^^^^^ error[invalid_annotation_arguments]: `@entry` takes no arguments
```

```langue
grammar foo; Bar = Baz: Bar '+' Bar @prec(left) | Quux: 'qux';
//                                   ^^^^ error[invalid_annotation_arguments]: `@prec` expects a precedence and `left`, `right`, `prefix` or `postfix`
```

## Valid

```langue
grammar foo; kind bar: hoisted; token baz = /qux/ @highlight(keyword); Quux @scope = baz @def(bar, outer) baz @def(bar, members) baz @ref(bar | bar) baz @ref(bar, member) corge:baz @ref(bar, in: corge) baz @def(bar, scope: corge);
```
