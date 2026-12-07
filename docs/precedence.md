Expressions with operators are usually written as one rule with an alternative for each operator. Rules can't be left-recursive, except for alternatives marked with `@prec`:

```langue
Expr =
  | Number: number
  | Variable: name
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix);
```

## Precedence

The first argument is the precedence. Higher numbers bind more tightly, so in `let x = 1 + 2 * 3;` the expression parses as `1 + (2 * 3)`. With whitespace left out:

```text
Binary@8..17
  Number@8..9
    number@8..9 "1"
  '+'@10..11 "+"
  Binary@12..17
    Number@12..13
      number@12..13 "2"
    '*'@14..15 "*"
    Number@16..17
      number@16..17 "3"
```

## Associativity

The second argument is the associativity, which also fixes the form of the alternative:

| Associativity | Form |
| --- | --- |
| `left` | `Expr operator Expr` |
| `right` | `Expr operator Expr` |
| `prefix` | `operator Expr` |
| `postfix` | `Expr operator` |

The operator can be more than one element. For example, a call is a postfix operator:

```langue
Call: callee:Expr '(' args:ExprList? ')' @prec(9, postfix)
```

Alternatives with `@prec` must be labeled.
