# editor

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

## Completion

```foo
let a; fn b { let c; } use a;
#                          ^ completion: a, b
```

## Definition

```foo
fn a {}
#  ^ def bar
use a;
#   ^ definition bar
```

## Format

```foo
let   a;
```

```foo formatted
let a;
```

## Highlight

```foo
let a; fn b {}
# ^ highlight: keyword
#   ^ highlight: variable
#         ^ highlight: function
```

## Hover

```foo
fn a {}
#  ^ hover: function a
```
