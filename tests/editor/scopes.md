# scopes

```langue
grammar foo;
kind function: hoisted;
kind variable: sequential;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Function | Let;
Function @scope = 'fn' name @def(function, outer) '{' Item* '}';
Let = 'let' name @def(variable) ';';
```

## Completion

```foo
fn a { let b; c
#             ^ error: expected one of `'fn'`, `'}'`, `'let'`, found `name` `c`
#             ^ completion: b, a, fn, let
```

```diagnostics
4:1: error: expected `'}'`, found end of file
```
