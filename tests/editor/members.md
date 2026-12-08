# members

```langue
grammar foo;
kind module: hoisted;
kind variable: sequential;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Module | Let | Use;
Module @scope = 'mod' name @def(module, members) '{' Item* '}';
Let = 'let' name @def(variable) ';';
Use = 'use' name @ref(module | variable) ('.' name @ref(module | variable, member))* ';';
```

## Completion

```foo
mod a { let b; } let c; use a.b;
#                             ^ completion: b
```
