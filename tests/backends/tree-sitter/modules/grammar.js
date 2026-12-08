module.exports = grammar({
  name: 'modules',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  word: $ => $.name,

  reserved: {
    global: $ => [
      'module',
      'fn',
      'let',
    ],
  },

  rules: {
    source_file: $ => optional($.File),

    File: $ => repeat1($._Item),

    _Item: $ => choice($.Module, $.Function, $.Let),

    Module: $ => seq('module', field('name', $.name), '{', field('items', repeat($._Item)), '}'),

    Function: $ => seq('fn', field('name', $.name), '(', field('params', optional($.Params)), ')', '=', field('body', $._Expr), ';'),

    Params: $ => seq($.name, repeat(seq(',', $.name))),

    Let: $ => seq('let', field('name', $.name), '=', field('value', $._Expr), ';'),

    _Expr: $ => choice($.Binary, $.Call, $.Member, $.Name, $.Number, $.Paren),

    Args: $ => seq($._Expr, repeat(seq(',', $._Expr))),

    Binary: $ => choice(prec.left(1, seq(field('lhs', $._Expr), field('op', choice('+', '-')), field('rhs', $._Expr))), prec.left(2, seq(field('lhs', $._Expr), field('op', choice('*', '/')), field('rhs', $._Expr)))),

    Call: $ => prec.left(3, seq(field('callee', $._Expr), '(', field('args', optional($.Args)), ')')),

    Member: $ => prec.left(3, seq(field('target', $._Expr), '.', field('member', $.name))),

    Name: $ => $.name,

    Number: $ => $.number,

    Paren: $ => seq('(', $._Expr, ')'),

    name: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    number: $ => /[0-9]+/,

    whitespace: $ => /\p{White_Space}+/,

    comment: $ => /#[^\n]*/,
  },
});
