langue can export a grammar to other parser generators, so the same grammar can drive editors and tools that langue doesn't support directly.

## Tree-sitter

```sh
langue generate tree-sitter calc.langue --output tree-sitter-calc
```

This writes a grammar, its queries and its metadata:

| File | Contents |
| --- | --- |
| `grammar.js` | The grammar |
| `queries/highlights.scm` | Highlights from `@highlight` annotations, keywords and `@def` kinds |
| `queries/locals.scm` | Scopes from `@scope`, definitions from `@def` and references from `@ref` |
| `queries/folds.scm` | Folds for scopes and for nodes that start with `(`, `[` or `{` |
| `queries/tags.scm` | Tags for code navigation, from `@def` and `@ref` |
| `tree-sitter.json` | Metadata for the Tree-sitter CLI and editors |

### Limitations

Tree-sitter's queries can't express everything langue's name resolution can:

- Definitions marked `@def(kind, outer)` or `@def(kind, members)` are left out of `locals.scm`, because Tree-sitter always adds a definition to its innermost scope. They're still tagged in `tags.scm`.
- References marked `@ref(kinds, member)` are left out of `locals.scm`, because Tree-sitter would resolve them to whatever definition is in scope.
- `locals.scm` ignores kinds, so a reference matches any earlier definition with the same name. Hoisted definitions are only visible after they appear.
- A `@ref` with several kinds, such as `@ref(function | variable)`, has no tag, since its tag would be ambiguous. Other tags are named after the kind, such as `@definition.function` or `@reference.type`.
- An element is only captured when every token the query would match has the same binding. For example, `name` tokens without a field are left out if only some of them are definitions.

`tree-sitter.json` is filled in from the grammar name, so `grammar foo;` gets the scope `source.foo`, the file type `foo` and the injection regex `^foo$`. The metadata version is a placeholder `0.1.0`, and there are no links. Edit these before publishing the grammar.

## Lark

```sh
langue generate lark calc.langue
```

This prints a Lark grammar. Grammars with lexer modes, and tokens whose regexes Lark would match differently, can't be exported. See [Lexing](/docs/grammars#lexing).
