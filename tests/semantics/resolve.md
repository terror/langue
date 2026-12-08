# resolve

```langue
grammar foo;
kind function: hoisted;
kind variable: sequential;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Function | Let | Use;
Function @scope = 'fn' name @def(function, outer) '{' Item* '}';
Let = 'let' name @def(variable) ';';
Use = 'use' name @ref(function | variable) ';';
```

## Diagnostics

```foo
let a; let a; fn a {} use b;
#   ^ def
#   ^ label: first defined here
#          ^ error: duplicate definition of `a`
#                ^ def
#                         ^ ref
#                         ^ error: undefined function or variable `b`
```

## Hoisted

```foo
use a; fn a {}
#   ^ ref bar
#         ^ def bar
```

## Sequential

```foo
use a; let a; use a;
#   ^ ref
#   ^ error: undefined function or variable `a`
#          ^ def bar
#                 ^ ref bar
```

## Shadowed

```foo
let a; fn b { let a; use a; } use a;
#   ^ def bar
#                 ^ def baz
#                        ^ ref baz
#                                 ^ ref bar
```

## Nested

```foo
fn a { fn b {} use b; } use b;
#         ^ def bar
#                  ^ ref bar
#                           ^ ref
#                           ^ error: undefined function or variable `b`
```

## Outer

<!-- snapshot -->

```foo
fn a { use a; }
#  ^ def bar
#          ^ ref bar
```
