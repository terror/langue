# members

```langue
grammar foo;
kind module: hoisted;
kind variable: sequential;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Module | Let | Use | Import;
Module @scope = 'mod' name @def(module, members) '{' Item* '}';
Let = 'let' name @def(variable) ';';
Use = 'use' Expr ';';
Import = 'import' name @ref(module) ('::' name @ref(module | variable, member))* ';';
Expr =
  | Member: Expr '.' name @ref(module | variable, member) @prec(1, postfix)
  | Call: Expr '(' ')' @prec(1, postfix)
  | Name: name @ref(module | variable);
```

## Member

```foo
mod a { let b; } use a.b;
#   ^ def bar
#           ^ def baz
#                    ^ ref bar
#                      ^ ref baz
```

## Nested

```foo
mod a { mod b { let c; } } use a.b.c;
#   ^ def bar
#           ^ def baz
#                   ^ def qux
#                              ^ ref bar
#                                ^ ref baz
#                                  ^ ref qux
```

## Unqualified

```foo
mod a { let b; } use b;
#           ^ def
#                    ^ ref
#                    ^ error: undefined module or variable `b`
```

## Import

```foo
mod a { let b; } import a::b;
#   ^ def bar
#           ^ def baz
#                       ^ ref bar
#                          ^ ref baz
```

## Call

```foo
mod a { let b; } use a().b;
#   ^ def bar
#                    ^ ref bar
#                        ^ unresolved
```

## Missing member

```foo
mod a { use a.b; let b; }
#   ^ def bar
#           ^ ref bar
#             ^ ref
#             ^ error: `a` has no module or variable `b`
#                    ^ def
```

## Variable

```foo
let a; use a.b;
#   ^ def bar
#          ^ ref bar
#            ^ unresolved
```

## Undefined

```foo
use a.b;
#   ^ ref
#   ^ error: undefined module or variable `a`
#     ^ ref
```
