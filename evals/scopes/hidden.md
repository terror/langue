# scopes

## Variables

```scopes
let x = 1;
#   ^ def x
let y = x + 2;
#   ^ def y
#       ^ ref x
print y;
#     ^ ref y
```

## Functions and parameters

```scopes
fn add(a, b) {
#  ^^^ def add
#      ^ def a
#         ^ def b
  return a + b;
#        ^ ref a
#            ^ ref b
}
print add(1, 2);
#     ^^^ ref add
```

## Calls before the definition

```scopes
print twice(2);
#     ^^^^^ ref twice
fn twice(n) {
#  ^^^^^ def twice
  return n * 2;
}
```

## Recursion

```scopes
fn loop(n) {
#  ^^^^ def loop
  return loop(n - 1);
#        ^^^^ ref loop
}
```

## Shadowing

```scopes
let x = 1;
#   ^ def outer
{
  let x = 2;
#     ^ def inner
  print x;
#       ^ ref inner
}
print x;
#     ^ ref outer
```

## Parameters shadow globals

```scopes
let n = 1;
#   ^ def global
fn f(n) {
#    ^ def parameter
  return n;
#        ^ ref parameter
}
print n;
#     ^ ref global
```

## Use before let

```scopes
print y;
#     ^ error
let y = 1;
```

## Out of scope

```scopes
{
  let z = 1;
}
print z;
#     ^ error
```

## Parameters are local

```scopes
fn f(a) {
  return a;
}
print a;
#     ^ error
```

## Nested functions

```scopes
fn outer(a) {
#        ^ def a
  fn inner(b) {
#    ^^^^^ def inner
    return a + b;
#          ^ ref a
  }
  return inner(a);
#        ^^^^^ ref inner
}
print inner(1);
#     ^^^^^ error
```
