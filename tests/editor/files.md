# files

```langue
grammar foo;
kind bar: hoisted @export;
token name = /[a-z]+/;
token path = /"[^"]*"/;
trivia space = /\s+/;
trivia comment = /#[^\n]*/;
Items = Item*;
Item @inline = Import | Def | Mod | Use;
Import = 'import' path @import;
Def = 'def' name @def(bar);
Mod @scope = 'mod' name @def(bar, members) '{' Item* '}';
Use = 'use' name @ref(bar) ('.' name @ref(bar, member))*;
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
#   ^ completion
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

## Unresolved import

```foo a.foo
import "b.foo"
#      ^^^^^^^ error[unresolved_import]
```

## Unused import

```foo a.foo
def baz
```

```foo b.foo
import "a.foo"
#      ^^^^^^^ warning[unused_import]
```

## Ambiguous name

```foo a.foo
def baz
```

```foo b.foo
def baz
```

```foo c.foo
import "a.foo"
import "b.foo"
use baz
#   ^^^ warning[ambiguous_name]
```

## Members

```foo a.foo
mod baz { def qux }
#             ^ def qux
```

```foo b.foo
import "a.foo"
use baz.qux
#       ^ ref qux
#       ^ definition qux
```

## Missing member

```foo a.foo
mod baz { }
```

```foo b.foo
import "a.foo"
use baz.qux
#       ^^^ error[undefined_member]: `baz` has no bar `qux`
```

## Completion

```foo a.foo
def baz
mod qux { def quux }
```

```foo b.foo
import "a.foo"
use baz
#   ^ completion: baz, qux
use qux.quux
#       ^ completion: quux
```

## Import path completion

```foo a.foo
def baz
```

```foo b.foo
import "a.foo"
#       ^ completion: a.foo, lib/c.foo
use baz
```

```foo lib/c.foo
def qux
```
