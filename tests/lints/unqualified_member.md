# unqualified_member

## Qualified

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, members) baz? '.' baz @ref(bar, member);
```

## Unqualified

```langue
grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, members) | baz? '.' baz @ref(bar, member);
//                                                                                                               ^^^^^^ error[unqualified_member]: `member` reference has nothing before it to qualify it
```
