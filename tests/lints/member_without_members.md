# member_without_members

## Members

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, members) '.' baz @ref(bar, member);
```

## Without members

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, outer) '.' baz @ref(bar, member);
//                                                                                                      ^^^^^^ warning[member_without_members]: `member` reference cannot resolve without a `@def` with `members`
```
