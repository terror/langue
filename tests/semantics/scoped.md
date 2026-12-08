# scoped

```langue
grammar foo;
kind variable: sequential;
token name = /[a-z]+/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Let | Use | For;
Let = 'let' Binding* 'in' body:Body 'end';
Binding = name @def(variable, scope: body) '=' name @ref(variable) ';';
For = 'for' name @def(variable, scope: body) 'do' body:Body 'end';
Body @scope = Item*;
Use = 'use' name @ref(variable) ';';
```

## Body

```foo
let a = a; in use a; end use a;
#   ^ def bar
#       ^ ref
#       ^ error: undefined variable `a`
#                 ^ ref bar
#                            ^ ref
#                            ^ error: undefined variable `a`
```

## For

```foo
for a do use a; end
#   ^ def bar
#            ^ ref bar
```
