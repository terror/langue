Annotations tell langue how names in your language bind. The language server uses them for diagnostics, go to definition, references, rename, document highlights and completion.

```langue
grammar blocks;

kind function: hoisted @builtin(print);
kind variable: sequential;

token name = /[a-z]+/;
trivia whitespace = /\s+/;

File = Item*;
Item @inline = Function | Let | Call;
Function @scope = 'fn' name:name @def(function, outer) '{' body:Item* '}';
Let = 'let' name:name @def(variable) ';';
Call = callee:name @ref(function | variable) ';';
```

## Kinds

`kind` declares a kind of name, such as a function or a variable, and when its definitions are visible:

- A `hoisted` definition is visible everywhere in its scope.
- A `sequential` definition is visible only after it.

`@builtin` lists names of a kind that are always defined, such as `print` above.

## Definitions and references

`@def(kind)` on a token makes it a definition of that kind. `@ref(kinds)` makes it a reference to a name of any of the listed kinds. A reference that doesn't resolve to a visible definition is reported as an error.

## Scopes

A rule marked `@scope` is a scope. Definitions inside it aren't visible outside it.

`@def(kind, outer)` adds the definition to the enclosing scope instead. Above, a function's name is visible next to the function, while its body is a scope of its own.

## Members

`@def(kind, members)` adds the definition to the enclosing scope, like `outer`, and makes the scope of its rule the definition's members. `@ref(kinds, member)` makes a reference to a member of whatever precedes it in the same rule, such as `b` in `a.b` or `a::b`:

```langue
grammar modules;

kind function: hoisted;
kind module: hoisted;
kind variable: sequential;

token name = /[a-z]+/;
token number = /[0-9]+/;
trivia whitespace = /\s+/;

File = Item*;
Item @inline = Module | Function | Let;
Module @scope = 'module' name @def(module, members) '{' Item* '}';
Function @scope = 'fn' name @def(function, outer) '(' name @def(variable) ')' '=' Expr ';';
Let = 'let' name @def(variable) '=' Expr ';';

Expr =
  | Call: Expr '(' Expr ')' @prec(1, postfix)
  | Member: Expr '.' name @ref(function | module | variable, member) @prec(1, postfix)
  | Name: name @ref(function | module | variable)
  | Number: number;
```

In `geometry.circle.area(1)`, `geometry` resolves as usual, `circle` is looked up among the members of `geometry`, and `area` among the members of `circle`. Literals such as `.` and `::` are skipped when finding what a member follows.

A member that doesn't exist is reported as an error only when what precedes it has members. A member of something langue can't resolve, such as the result of a call, isn't reported.

## Imports and exports

`@export` on a kind makes its definitions visible from other files in the workspace with the same extension:

```langue
grammar modules;

kind function: hoisted @export;

token name = /[a-z]+/;
token path = /"[^"]*"/;
trivia whitespace = /\s+/;

File = Item*;
Item @inline = Import | Function | Call;
Import = 'import' path @import ';';
Function = 'fn' name:name @def(function) ';';
Call = callee:name @ref(function) ';';
```

If any element in the grammar is marked `@import`, exported definitions are visible only from files a document imports. The import is a path relative to the document, and quotes around it are removed.

## Unused definitions

`@unused` on a kind reports a warning for each definition of that kind that no reference resolves to:

```langue
kind variable: sequential @unused;
```

Editors show these definitions faded out. If a definition's node contains no other definitions or references, and the document still parses without errors once the node is removed, the warning comes with a quick fix that removes it.

Top-level definitions of an `@export` kind are never reported, since other files may use them.
