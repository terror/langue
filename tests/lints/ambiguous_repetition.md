# ambiguous_repetition

## Distinguished by second token

```langue
grammar foo; Bar = 'baz'* 'baz' 'qux';
```

## Greedy

```langue
grammar foo; Bar = ('baz' 'qux')* @greedy 'baz' 'qux';
```

## Optional

```langue
grammar foo; Bar = ('baz'?)? 'qux' 'quux';
//                  ^^^^^^^^ error[ambiguous_repetition]: ambiguous `?`: matching and skipping can both begin with `'qux' 'quux'`
// help: add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `'qux' 'quux'`
```

## Star

```langue
grammar foo; Bar = ('baz' 'qux')* 'baz' 'qux';
//                  ^^^^^^^^^^^^^ error[ambiguous_repetition]: ambiguous `*`: matching and skipping can both begin with `'baz' 'qux'`
// help: add `@greedy` after it to match whenever possible, or change the grammar so that what follows can't begin with `'baz' 'qux'`
```
