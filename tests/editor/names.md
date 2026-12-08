# names

```langue
grammar foo;
kind bar: hoisted;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = (Def | Use)*;
Def = 'def' name @def(bar);
Use = 'use' name @ref(bar);
```

## Definition

```foo
def a use a
#   ^ def baz
#         ^ definition baz
```

## Hover

```foo
def a use a
#         ^ hover: bar a
```
