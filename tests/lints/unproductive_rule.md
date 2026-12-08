# unproductive_rule

## Productive

```langue
grammar foo; token bar = /bar/; Baz = bar Qux; Qux = 'quux' Baz?;
```

## Unproductive

```langue
grammar foo; Bar = 'baz' Bar;
//           ^^^ error[unproductive_rule]: rule `Bar` can never match
// help: every alternative of `Bar` needs a rule that can never match, such as `Bar` itself; add an alternative without one, or make the recursion optional with `?` or `*`
```

```langue
grammar foo; Bar = 'baz' Bar+;
//           ^^^ error[unproductive_rule]: rule `Bar` can never match
// help: every alternative of `Bar` needs a rule that can never match, such as `Bar` itself; add an alternative without one, or make the recursion optional with `?` or `*`
```
