# left_recursion

## Direct

```langue
grammar foo; Bar = Bar 'baz' | 'qux';
//           ^^^ error[left_recursion]: rule `Bar` is left-recursive
// help: use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Bar '+' rhs:Bar @prec(1, left)`
```

## Indirect through nullable prefix

```langue
grammar foo; Bar = 'baz'? Qux; Qux = Bar 'quux';
//           ^^^ error[unproductive_rule]: rule `Bar` can never match
// help: every alternative of `Bar` needs a rule that can never match, such as `Bar` itself; add an alternative without one, or make the recursion optional with `?` or `*`
//           ^^^ error[left_recursion]: rule `Bar` is left-recursive
// help: use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Bar '+' rhs:Bar @prec(1, left)`
//                             ^^^ error[unproductive_rule]: rule `Qux` can never match
// help: every alternative of `Qux` needs a rule that can never match, such as `Qux` itself; add an alternative without one, or make the recursion optional with `?` or `*`
//                             ^^^ error[left_recursion]: rule `Qux` is left-recursive
// help: use repetition, such as `Item (',' Item)*`, or for an operator, label the alternative and add `@prec`, such as `Add: lhs:Qux '+' rhs:Qux @prec(1, left)`
```
