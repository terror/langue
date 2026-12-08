# placement_without_scope

## Scope

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, outer);
```

## Without scope

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar, outer);
//                                                                      ^^^^^ error[placement_without_scope]: `outer` can only be used in a `@scope` rule
```

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux = baz @def(bar, members);
//                                                                      ^^^^^^^ error[placement_without_scope]: `members` can only be used in a `@scope` rule
```
