langue is a language workbench. You describe a language with a grammar, and langue gives you a parser, a formatter and a language server for it, without any other code.

```langue
grammar json;

token string = /"([^"\\]|\\.)*"/ @highlight(string);
token number = /-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/ @highlight(number);
trivia whitespace = /\s+/;

Value =
  | Object: '{' members:MemberList? '}'
  | Array: '[' elements:ElementList? ']'
  | String: string
  | Number: number
  | True: 'true'
  | False: 'false'
  | Null: 'null';
MemberList = Member (',' Member)*;
Member = key:string ':' value:Value;
ElementList = Value (',' Value)*;
```

From this grammar langue can:

- parse JSON into a lossless syntax tree, recovering from errors;
- format JSON documents;
- run a language server with diagnostics, semantic highlighting, folding and selection ranges;
- generate a typed Rust API over the syntax tree;
- export a Tree-sitter or Lark grammar.

Annotations such as `@def` and `@ref` describe how names bind, which adds go to definition, references, rename and completion to the language server.

## Where to go next

- [Installation](/docs/installation) covers installing the command line tool.
- [A calculator language](/docs/calculator) walks through writing a grammar and using the tools it gives you.
- [Grammars](/docs/grammars) explains how grammars are written.
- The [playground](/playground) runs langue in your browser, so you can try a grammar without installing anything.
