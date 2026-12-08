# anchored

```langue
grammar foo;
kind field: hoisted;
kind type: hoisted;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Struct | New;
Struct @scope = 'struct' name @def(type, members) '{' Field* '}';
Field = name @def(field) ';';
New = 'new' ty:name @ref(type) '{' Init* '}';
Init = name @ref(field, in: ty) ';';
```

## Field

```foo
struct a { b; } new a { b; c; }
#      ^ def bar
#          ^ def baz
#                   ^ ref bar
#                       ^ ref baz
#                          ^ ref
#                          ^ error: `a` has no field `c`
```
