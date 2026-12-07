langue can export a grammar to other parser generators, so the same grammar can drive editors and tools that langue doesn't support directly.

## Tree-sitter

```sh
langue generate tree-sitter calc.langue --output tree-sitter-calc
```

This writes `grammar.js` and `queries/highlights.scm`. The highlight queries come from `@highlight` annotations and keywords.

## Lark

```sh
langue generate lark calc.langue
```

This prints a Lark grammar.
