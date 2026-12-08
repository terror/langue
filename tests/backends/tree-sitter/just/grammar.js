module.exports = grammar({
  name: 'just',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  conflicts: $ => [
    [$.Justfile],
  ],

  word: $ => $.name,

  reserved: {
    global: $ => [
      'alias',
      'export',
      'import',
      'mod',
      'set',
      'if',
      'else',
    ],
  },

  rules: {
    source_file: $ => optional($.Justfile),

    Justfile: $ => repeat1(choice($.Alias, $.Assignment, $.Attribute, $.Import, $.Module, $.Recipe, $.Setting, $.newline)),

    Alias: $ => prec.right(seq('alias', field('name', $.name), ':=', field('target', $.name), choice($.newline, blank()))),

    Assignment: $ => prec.right(seq(optional('export'), field('name', $.name), ':=', field('value', $._Expression), choice($.newline, blank()))),

    Attribute: $ => prec.right(seq('[', field('names', $.name), repeat(seq(',', $.name)), ']', choice($.newline, blank()))),

    Import: $ => prec.right(seq('import', optional('?'), field('path', $.string), choice($.newline, blank()))),

    Module: $ => prec.right(seq('mod', optional('?'), field('name', $.name), field('path', optional($.string)), choice($.newline, blank()))),

    Setting: $ => prec.right(seq('set', field('name', $.name), optional(seq(':=', field('value', choice($._Expression, seq('[', optional($.Arguments), ']'))))), choice($.newline, blank()))),

    Recipe: $ => prec.right(seq(optional('@'), field('name', $.name), field('parameters', repeat($.Parameter)), ':', field('dependencies', repeat($.Dependency)), optional(seq('&&', repeat($.Dependency))), choice($.newline, blank(), field('body', $.Body)))),

    Body: $ => prec.right(seq($.indent, $.Line, repeat(seq($.continuation, $.Line)), choice($.dedent, blank()))),

    Line: $ => repeat1(choice($.text, $.Interpolation)),

    Interpolation: $ => seq($.open, $._Expression, $.close),

    Parameter: $ => seq(optional(choice('+', '*')), optional('$'), field('name', $.name), optional(seq('=', field('default', $._Expression)))),

    Dependency: $ => choice(field('name', $.name), seq('(', field('name', $.name), field('arguments', repeat($.Argument)), ')')),

    Argument: $ => choice($.string, $.backtick, $.name, seq('(', $._Expression, ')')),

    _Expression: $ => choice($.Concat, $.Join, $.Conditional, $.Call, $.Variable, $.String, $.Backtick, $.Group),

    Arguments: $ => seq($._Expression, repeat(seq(',', $._Expression))),

    Concat: $ => prec.left(1, seq(field('lhs', $._Expression), field('op', '+'), field('rhs', $._Expression))),

    Join: $ => prec.left(1, seq(field('lhs', $._Expression), field('op', '/'), field('rhs', $._Expression))),

    Conditional: $ => seq('if', field('lhs', $._Expression), field('op', choice('==', '!=', '=~')), field('rhs', $._Expression), '{', field('then', $._Expression), '}', 'else', '{', field('otherwise', $._Expression), '}'),

    Call: $ => seq(field('function', $.name), '(', field('arguments', optional($.Arguments)), ')'),

    Variable: $ => $.name,

    String: $ => $.string,

    Backtick: $ => $.backtick,

    Group: $ => seq('(', $._Expression, ')'),

    name: $ => /[A-Za-z_][A-Za-z0-9_-]*/,

    string: $ => /'[^']*'|"([^"\\]|\\.)*"/,

    backtick: $ => /`[^`]*`/,

    indent: $ => /(\r?\n[ \t]*)*\r?\n[ \t]+/,

    newline: $ => /(\r?\n[ \t]*)+/,

    text: $ => /[^{\n]+|\{/,

    continuation: $ => /(\r?\n[ \t]*)*\r?\n[ \t]+/,

    dedent: $ => /(\r?\n[ \t]*)+/,

    open: $ => /\{\{/,

    close: $ => /\}\}/,

    whitespace: $ => /[ \t]+/,

    comment: $ => /#[^\n]*/,
  },
});
