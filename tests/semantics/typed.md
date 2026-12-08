# typed

```langue
grammar foo;
kind field: hoisted;
kind type: hoisted;
kind variable: hoisted;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Struct | Let | Use;
Struct @scope = 'struct' name @def(type, members) '{' Field* '}';
Field = name @def(field) ':' Type @type ';';
Let = 'let' name @def(variable) ':' Type @type ';';
Type = name @ref(type | variable);
Use = 'use' Expr ';';
Expr =
  | Member: Expr '.' name @ref(field, member) @prec(1, postfix)
  | Name: name @ref(variable);
```

## Chained

```foo
struct a { b: a; } let c: a; use c.b.b;
#      ^ def bar
#          ^ def baz
#             ^ ref bar
#                      ^ def qux
#                         ^ ref bar
#                                ^ ref qux
#                                  ^ ref baz
#                                    ^ ref baz
```

## Declared later

```foo
use c.b; let c: a; struct a { b: a; }
#   ^ ref bar
#     ^ ref baz
#            ^ def bar
#               ^ ref qux
#                         ^ def qux
#                             ^ def baz
#                                ^ ref qux
```

## Missing field

```foo
struct a { b: a; } let c: a; use c.d;
#                      ^ def bar
#                                ^ ref bar
#                                  ^ ref
#                                  ^ error: `c` has no field `d`
```

## Cycle

```foo
let c: c; use c.b;
#   ^ def bar
#      ^ ref bar
#             ^ ref bar
#               ^ ref
```
