# ambiguous_alternatives

## Distinguished by second token

```langue
grammar foo; token bar = /baz/; Qux = Quux: bar '(' | Corge: bar;
```

## Labeled alternatives

```langue
grammar foo;
Bar = Baz: 'qux' 'quux' | Corge: 'qux' 'quux';
//    ^^^^^^^^^^^^^^^^^ label: conflicting alternative
//                        ^^^^^^^^^^^^^^^^^^^ error[ambiguous_alternatives]: ambiguous alternatives: both can begin with `'qux' 'quux'`
// help: merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them
```

## Nested choice

```langue
grammar foo;
Bar = ('baz' | 'baz') 'qux';
//     ^^^^^ label: conflicting alternative
//             ^^^^^ error[ambiguous_alternatives]: ambiguous alternatives: both can begin with `'baz' 'qux'`
// help: merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them
```
