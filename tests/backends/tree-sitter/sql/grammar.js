module.exports = grammar({
  name: 'sql',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  rules: {
    source_file: $ => optional($.Statements),

    Statements: $ => repeat1(seq($.Select, ';')),

    Select: $ => seq($.select, optional($.distinct), field('columns', $.Columns), $.from, field('tables', $.Tables), field('where', optional($.Where)), field('group', optional($.Group)), field('order', optional($.Order)), field('limit', optional($.Limit))),

    Columns: $ => choice('*', seq($.Column, repeat(seq(',', $.Column)))),

    Column: $ => seq(field('value', $._Expr), field('alias', optional($.Alias))),

    Alias: $ => seq(optional($.as), field('name', $._Identifier)),

    Tables: $ => seq($.Table, repeat(seq(',', $.Table)), repeat($.Join)),

    Table: $ => seq(field('name', $._Identifier), field('alias', optional($.Alias))),

    Join: $ => seq(optional(choice($.inner, $.left)), $.join, field('table', $.Table), $.on, field('condition', $._Expr)),

    Where: $ => seq($.where, field('condition', $._Expr)),

    Group: $ => seq($.group, $.by, $._Expr, repeat(seq(',', $._Expr)), optional($.Having)),

    Having: $ => seq($.having, field('condition', $._Expr)),

    Order: $ => seq($.order, $.by, $.Ordering, repeat(seq(',', $.Ordering))),

    Ordering: $ => seq(field('value', $._Expr), field('direction', optional(choice($.asc, $.desc)))),

    Limit: $ => seq($.limit, field('count', $.number)),

    _Identifier: $ => choice($.name, $.quoted),

    _Expr: $ => choice($.Reference, $.Number, $.String, $.Null, $.Call, $.Paren, $.Or, $.And, $.Not, $.Is, $.Compare, $.Add, $.Multiply, $.Negate),

    Reference: $ => seq($._Identifier, optional(seq('.', $._Identifier))),

    Number: $ => $.number,

    String: $ => $.string,

    Null: $ => $.null,

    Call: $ => seq(field('function', $.name), '(', optional(choice(seq($._Expr, repeat(seq(',', $._Expr))), '*')), ')'),

    Paren: $ => seq('(', field('inner', $._Expr), ')'),

    Or: $ => prec.left(1, seq(field('lhs', $._Expr), $.or, field('rhs', $._Expr))),

    And: $ => prec.left(2, seq(field('lhs', $._Expr), $.and, field('rhs', $._Expr))),

    Not: $ => prec.right(3, seq($.not, field('operand', $._Expr))),

    Is: $ => prec.left(4, seq(field('operand', $._Expr), $.is, optional($.not), $.null)),

    Compare: $ => prec.left(4, seq(field('lhs', $._Expr), field('op', choice('=', '<>', '!=', '<', '>', '<=', '>=')), field('rhs', $._Expr))),

    Add: $ => prec.left(5, seq(field('lhs', $._Expr), field('op', choice('+', '-')), field('rhs', $._Expr))),

    Multiply: $ => prec.left(6, seq(field('lhs', $._Expr), field('op', choice('*', '/', '%')), field('rhs', $._Expr))),

    Negate: $ => prec.right(7, seq('-', field('operand', $._Expr))),

    select: $ => /select/i,

    distinct: $ => /distinct/i,

    from: $ => /from/i,

    where: $ => /where/i,

    join: $ => /join/i,

    inner: $ => /inner/i,

    left: $ => /left/i,

    on: $ => /on/i,

    group: $ => /group/i,

    order: $ => /order/i,

    by: $ => /by/i,

    having: $ => /having/i,

    asc: $ => /asc/i,

    desc: $ => /desc/i,

    limit: $ => /limit/i,

    as: $ => /as/i,

    and: $ => /and/i,

    or: $ => /or/i,

    not: $ => /not/i,

    is: $ => /is/i,

    null: $ => /null/i,

    name: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    quoted: $ => /"([^"]|"")*"/,

    number: $ => /[0-9]+(\.[0-9]+)?/,

    string: $ => /'([^']|'')*'/,

    whitespace: $ => /\p{White_Space}+/,

    comment: $ => /--[^\n]*/,
  },
});
