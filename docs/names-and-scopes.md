This tutorial adds functions, blocks and imports to the calculator from [A calculator language](/docs/calculator). Along the way it covers how langue decides what a name refers to, which drives diagnostics, go to definition, references, rename and completion in the language server.

## The grammar

Here is the calculator grammar with functions, calls and blocks added:

```langue
grammar calc;

kind function: hoisted @builtin(sqrt);
kind parameter: sequential;
kind variable: sequential;

token number = /[0-9]+(\.[0-9]+)?/ @highlight(number);
token name = /[a-z_][a-z0-9_]*/;
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/;

Program = Statement*;

Statement @inline = Function | Block | Let | Print;

Function @scope =
  'fn' name:name @def(function, outer) '(' params:Params? ')' '=' body:Expr ';';

Params = name @def(parameter) (',' name @def(parameter))*;

Block @scope = '{' Statement* '}';

Let = 'let' name:name @def(variable) '=' value:Expr ';';

Print = 'print' value:Expr ';';

Expr =
  | Number: number
  | Call: callee:name @ref(function) '(' args:Args? ')'
  | Variable: name @ref(variable | parameter)
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix)
  | Binary: lhs:Expr op:'^' rhs:Expr @prec(4, right);

Args = Expr (',' Expr)*;
```

`Statement` is now an `@inline` rule, so each kind of statement is a node of its own rather than a labeled alternative. The grammar accepts programs like this:

```text
print area(2);

fn area(r) = pi() * r ^ 2;
fn pi() = 3.14159;

let x = 1;
{
  let x = 2;
  print x + sqrt(x);
}
```

## Kinds

A `kind` declares a kind of name. This grammar has three: functions, parameters and variables.

Each kind is either `hoisted` or `sequential`:

- A hoisted definition is visible everywhere in its scope, before and after it. That's why `print area(2);` can call `area` before it's defined.
- A sequential definition is visible only after the node that contains it ends. A variable defined by `let` is visible after the `let` statement, so `let x = x + 1;` doesn't refer to itself.

The kind's name is also used by the language server. Names are highlighted with their kind's name as the semantic token type, so kinds named after standard token types, such as `function`, `parameter` and `variable`, get the editor's usual colors. Hover shows the kind and the name, such as `function area`.

`@builtin` lists names of a kind that are always defined, so `sqrt` can be called without a definition.

## Definitions and references

`@def(kind)` after a token makes it a definition, and `@ref(kinds)` makes it a reference. A reference can accept several kinds separated by `|`, so a `Variable` can name either a variable or a parameter.

A reference that doesn't resolve is reported. In this program:

```text
print y;
print f(1);
```

The language server reports `` undefined variable or parameter `y` `` and `` undefined function `f` ``.

Two definitions of the same kind and name in the same scope are reported as `` duplicate definition of `a` ``:

```text
fn f(a, a) = a;
```

## Scopes

A rule marked `@scope` is a scope. Definitions inside it aren't visible outside it. The whole file is a scope too.

Here, `Function` and `Block` are scopes:

```text
{
  let y = 2;
  print y;
}
print y;
```

The first `print y` is fine. The second is outside the block, so `y` is undefined there.

A reference resolves to the nearest visible definition, looking in its own scope first and then in each enclosing scope. Definitions in an inner scope can reuse names from an outer one:

```text
let x = 1;
{
  let x = 2;
  print x;
}
```

`print x` refers to the inner `x`.

## Outer definitions

A function's parameters belong inside the function, but its name has to be visible next to it. `@def(function, outer)` adds the name to the scope that encloses the function rather than the function's own scope, while the parameters stay inside.

`outer` can only be used in a `@scope` rule. `langue check` reports it anywhere else.

## Imports

So far, every name is defined in the same file. To share functions between files, mark the kind with `@export` and add an import statement:

```langue
grammar calc;

kind function: hoisted @export @builtin(sqrt);
kind parameter: sequential;
kind variable: sequential;

token number = /[0-9]+(\.[0-9]+)?/ @highlight(number);
token name = /[a-z_][a-z0-9_]*/;
token path = /"[^"]*"/;
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/;

Program = Statement*;

Statement @inline = Import | Function | Block | Let | Print;

Import = 'import' path @import ';';

Function @scope =
  'fn' name:name @def(function, outer) '(' params:Params? ')' '=' body:Expr ';';

Params = name @def(parameter) (',' name @def(parameter))*;

Block @scope = '{' Statement* '}';

Let = 'let' name:name @def(variable) '=' value:Expr ';';

Print = 'print' value:Expr ';';

Expr =
  | Number: number
  | Call: callee:name @ref(function) '(' args:Args? ')'
  | Variable: name @ref(variable | parameter)
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix)
  | Binary: lhs:Expr op:'^' rhs:Expr @prec(4, right);

Args = Expr (',' Expr)*;
```

Now one file can define functions:

```text
fn area(r) = pi() * r ^ 2;
fn pi() = 3.14159;
```

And another can use them:

```text
import "geometry.calc";

print area(2);
```

`@export` makes top-level definitions of a kind visible from other files with the same extension. Functions defined inside a block aren't exported, and neither are variables, since their kind isn't marked.

`@import` on the `path` token makes it an import. The path is relative to the importing file, and quotes around it are removed. Once a grammar uses `@import`, a file sees only the exports of the files it imports directly. Without `@import`, every file sees the exports of every other file.

When the language server opens the first file with an extension, it reads the other files with that extension in the workspace, skipping files ignored by `.gitignore`. If the editor supports it, the server also watches those files for changes.

The [playground](/playground) and `Language::analyze` look at one file at a time, so they report names from other files as undefined.

## Next steps

- [Name resolution](/docs/name-resolution) is the reference for these annotations.
- [Using the typed Rust API](/docs/typed-rust-api) writes an interpreter for the calculator in Rust.
