This tutorial builds a small calculator language with variables, arithmetic and comments. From one grammar file you'll get a parser, a language server and a formatter for it, without writing any other code.

You'll need the `langue` command. See [Installation](/docs/installation).

## A first grammar

Create a file called `calc.langue`:

```langue
grammar calc;

token number = /[0-9]+(\.[0-9]+)?/ @highlight(number);
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/;

Program = Statement*;

Statement = 'print' value:Expr ';';

Expr = Number: number;
```

The grammar defines one token, `number`, and two kinds of trivia. Trivia may appear between any two tokens, and `langue` keeps it in the syntax tree. Trivia whose name contains `comment` is highlighted as a comment.

`Program` is the first rule, so parsing starts there. A program is any number of statements, and for now the only statement is `print` followed by an expression.

Check the grammar:

```sh
langue check calc.langue
```

It prints nothing when the grammar has no errors. Now write a program in `input.calc`:

```text
print 42; # the answer
```

And parse it:

```sh
langue parse calc.langue input.calc
```

```text
ROOT@0..23
  Program@0..9
    Statement@0..9
      'print'@0..5 "print"
      whitespace@5..6 " "
      Number@6..8
        number@6..8 "42"
      ';'@8..9 ";"
  whitespace@9..10 " "
  comment@10..22 "# the answer"
  whitespace@22..23 "\n"
```

Each line is a node or a token with its byte range. The tree is lossless: it holds every character of the input, including whitespace and comments.

## Operators

Expressions refer to themselves, so a rule for addition starts with `Expr`:

```langue
Expr =
  | Number: number
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr;
```

`langue check` rejects this with ``rule `Expr` is left-recursive``. Left recursion is only allowed in alternatives marked with `@prec`, which gives them a precedence and an associativity:

```langue
grammar calc;

token number = /[0-9]+(\.[0-9]+)?/ @highlight(number);
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/;

Program = Statement*;

Statement = 'print' value:Expr ';';

Expr =
  | Number: number
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix)
  | Binary: lhs:Expr op:'^' rhs:Expr @prec(4, right);
```

Higher numbers bind more tightly, so `1 + 2 * 3` is `1 + (2 * 3)`. `left` makes `1 - 2 - 3` mean `(1 - 2) - 3`, and `right` makes `2 ^ 3 ^ 2` mean `2 ^ (3 ^ 2)`. `prefix` is for operators that come before their operand.

Negation has a lower precedence than `^`, so `-2 ^ 2` is `-(2 ^ 2)`. With whitespace left out:

```text
Negate@6..12
  '-'@6..7 "-"
  Binary@7..12
    Number@7..8
      number@7..8 "2"
    '^'@9..10 "^"
    Number@11..12
      number@11..12 "2"
```

The three `Binary` alternatives share a label, so they all produce `Binary` nodes. Alternatives with the same label must have the same fields. See [Precedence](/docs/precedence) for more.

## Variables

Variables need a token for names, a statement that defines them, and an expression that uses them. Here is the finished grammar:

```langue
grammar calc;

kind variable: sequential;

token number = /[0-9]+(\.[0-9]+)?/ @highlight(number);
token name = /[a-z_][a-z0-9_]*/;
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/;

Program = Statement*;

Statement =
  | Let: 'let' name:name @def(variable) '=' value:Expr ';'
  | Print: 'print' value:Expr ';';

Expr =
  | Number: number
  | Variable: name @ref(variable)
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix)
  | Binary: lhs:Expr op:'^' rhs:Expr @prec(4, right);
```

`'let'` and `'print'` also match the `name` pattern. When a literal and a token match the same text, the literal wins, so `let` and `print` are keywords and can't be used as variable names.

`kind variable: sequential` declares a kind of name. `@def(variable)` marks the name in a `let` as a definition and `@ref(variable)` marks the name in an expression as a reference. A sequential definition is visible only after the statement that contains it, so in this program the language server reports `` undefined variable `y` ``:

```text
print y;
let y = 1;
```

Defining the same variable twice is reported as `` duplicate definition of `y` ``. [Names and scopes](/docs/names-and-scopes) goes further, with functions, blocks and imports.

## Errors

The parser recovers from syntax errors and keeps going:

```text
print 1 +; print 2;
```

`langue parse` prints the tree followed by the errors:

```text
error@9..10: expected one of `'('`, `'-'`, `number`, `name`, found `;`
```

The tree still has both statements. The missing operand becomes an empty `Expr` node, and the second `print` parses normally.

## Playground

The [playground](/playground) runs langue in your browser. Paste the grammar into the grammar pane and a program into the input pane. The tree tab shows the syntax tree as you type, and errors in either pane, including undefined variables, are listed below it. The other tabs show the generated Rust, Tree-sitter and Lark code.

Share copies a link to the playground with your grammar and input.

## Editor support

`langue serve` runs a language server for the grammar over standard input and output. Editors start it for you once they're set up.

For VS Code, `langue package` generates an extension:

```sh
langue package vscode calc.langue
```

This writes the extension to `vscode-calc`. It registers `.calc` files, highlights them with a TextMate grammar before the server starts, closes brackets, toggles `#` comments, and runs `langue serve` with its own copy of the grammar. It uses the `langue` on your `PATH`. To build and install it:

```sh
cd vscode-calc
npm install
npx @vscode/vsce package --allow-missing-repository --skip-license
code --install-extension calc-0.0.0.vsix
```

In Neovim, configure the server directly:

```lua
vim.filetype.add({ extension = { calc = 'calc' } })

vim.lsp.config('calc', {
  cmd = { 'langue', 'serve', '/path/to/calc.langue' },
  filetypes = { 'calc' },
})

vim.lsp.enable('calc')
```

Opening a `.calc` file now gives you:

- syntax errors and undefined variables as diagnostics;
- highlighting for keywords, numbers, comments and variables;
- go to definition, references and rename for variables;
- completion of keywords and variables in scope;
- formatting.

The server reads the grammar when it starts, so restart it after changing the grammar. The VS Code extension has its own copy of the grammar, so package and install it again instead. See [Editors](/docs/editors) and [Packaging](/docs/packaging) for more.

## Formatting

`langue format` formats a file and prints the result. Given this `messy.calc`:

```text
let   total =  (
1 +
     2
) ;



print   total*2;
```

`langue format calc.langue messy.calc` prints:

```text
let total = (
  1 +
  2
) ;

print total*2;
```

The formatter collapses runs of spaces into one, keeps at most one blank line, and indents lines inside brackets by two spaces. It keeps your line breaks, and doesn't add spaces where there were none. A file with syntax errors isn't formatted.

## Next steps

- [Names and scopes](/docs/names-and-scopes) adds functions, blocks and imports.
- [Using the typed Rust API](/docs/typed-rust-api) writes an interpreter for this language in Rust.
