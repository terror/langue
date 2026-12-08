# members

## Namespace members

```members
namespace math {
#         ^^^^ def math
  const pi = 3;
#       ^^ def pi
  fn square(x) = x * x;
#    ^^^^^^ def square
#           ^ def x
#                ^ ref x
}
print math::square(math::pi);
#     ^^^^ ref math
#           ^^^^^^ ref square
#                        ^^ ref pi
```

## Nested namespaces

```members
namespace math {
  namespace trig {
#           ^^^^ def trig
    fn sin(x) = x;
#      ^^^ def sin
  }
}
print math::trig::sin(1);
#           ^^^^ ref trig
#                 ^^^ ref sin
```

## Unqualified inside a namespace

```members
namespace math {
  fn double(x) = x + x;
#    ^^^^^^ def double
  fn quadruple(x) = double(double(x));
#                   ^^^^^^ ref double
#                          ^^^^^^ ref double
}
```

## Enum variants

```members
enum color { red, green, blue }
#    ^^^^^ def color
#                 ^^^^^ def green
print color::green;
#     ^^^^^ ref color
#            ^^^^^ ref green
```

## Unknown member

```members
namespace math {
  const pi = 3;
}
print math::tau;
#           ^^^ error
```

## Unknown variant

```members
enum color { red }
print color::purple;
#            ^^^^^^ error
```

## Members aren't visible outside

```members
namespace math {
  const pi = 3;
}
print pi;
#     ^^ error
```

## Variants aren't visible unqualified

```members
enum color { red }
print red;
#     ^^^ error
```

## Parameters

```members
fn f(a) = a;
#    ^ def a
#         ^ ref a
print a;
#     ^ error
```
