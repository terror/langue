# files

```langue
grammar foo;
kind bar: hoisted @export;
token name = /[a-z]+/;
token path = /"[^"]*"/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = (Import | Def | Use)*;
Import = 'import' path @import;
Def = 'def' name @def(bar);
Use = 'use' name @ref(bar);
```

## Imported

```foo a.foo
def baz
#   ^ def baz
```

```foo b.foo
import "a.foo"
use baz
#   ^ ref baz
#   ^ definition baz
```

## Not imported

```foo a.foo
def baz
```

```foo b.foo
use baz
#   ^ unresolved
#   ^^^ error[undefined_name]
```

## Directory

```foo lib/a.foo
def baz
#   ^ def baz
```

```foo main.foo
import "lib/a.foo"
use baz
#   ^ ref baz
#   ^ definition baz
```
