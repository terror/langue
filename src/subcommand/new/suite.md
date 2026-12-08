# {{name}}

## Variables

```{{name}}
let x = 1 + 2;
#   ^ def x
let y = x * 2;
#       ^ ref x
```

## Formatting

```{{name}}
let   x =  1;
```

```{{name}} formatted
let x = 1;
```

## Undefined variable

```{{name}}
let x = y;
#       ^ error: undefined variable `y`
```
