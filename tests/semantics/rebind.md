# rebind

```langue
grammar foo;
kind variable: sequential;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = (Let | Use)*;
Let = 'let' name @def(variable, rebind) ('=' name @ref(variable))? ';';
Use = 'use' name @ref(variable) ';';
```

## Rebind

```foo
let a; let a = a; use a;
#   ^ def bar
#          ^ def baz
#              ^ ref bar
#                     ^ ref baz
```
