# duplicate_definition

## Kind

```langue
grammar foo; kind bar: hoisted; kind bar: sequential;
//                ^^^ label: first defined here
//                                   ^^^ error[duplicate_definition]: duplicate definition of `bar`
```

## Kinds and tokens are separate

```langue
grammar foo; kind bar: hoisted; token bar = /baz/; Qux = bar;
```

## Label

```langue
grammar foo; token Bar = /baz/; Qux = Bar: 'quux' | Corge: Bar;
//                 ^^^ label: first defined here
//                                    ^^^ error[duplicate_definition]: duplicate definition of `Bar`
```

```langue
grammar foo; Bar = Baz: 'qux' | Quux: 'corge' Baz; Baz = 'grault';
//                 ^^^ label: first defined here
//                                                 ^^^ error[duplicate_definition]: duplicate definition of `Baz`
```

## Rule and token

```langue
grammar foo; token Bar = /baz/; Bar = 'qux';
//                 ^^^ label: first defined here
//                              ^^^ error[duplicate_definition]: duplicate definition of `Bar`
```

## Token and trivia

```langue
grammar foo; token bar = /baz/; trivia bar = /qux/;
//                 ^^^ label: first defined here
//                                     ^^^ error[duplicate_definition]: duplicate definition of `bar`
```
