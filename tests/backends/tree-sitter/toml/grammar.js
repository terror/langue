module.exports = grammar({
  name: 'toml',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  conflicts: $ => [
    [$.Array],
  ],

  word: $ => $.bare,

  rules: {
    source_file: $ => optional($.Document),

    Document: $ => repeat1($._Item),

    _Item: $ => choice($.Pair, $.Table, $.ArrayTable),

    Table: $ => seq('[', field('key', $.Key), ']'),

    ArrayTable: $ => seq('[', '[', field('key', $.Key), ']', ']'),

    Pair: $ => seq(field('key', $.Key), '=', field('value', $._Value)),

    Key: $ => seq($._Simple, repeat(seq('.', $._Simple))),

    _Simple: $ => choice($.bare, $.string, $.literal, $.integer),

    _Value: $ => choice($.String, $.Integer, $.Float, $.DateTime, $.True, $.False, $.Array, $.InlineTable),

    String: $ => choice($.string, $.multiline, $.literal, $.multiline_literal),

    Integer: $ => $.integer,

    Float: $ => $.float,

    DateTime: $ => choice($.datetime, $.time),

    True: $ => prec(0, 'true'),

    False: $ => prec(0, 'false'),

    Array: $ => seq('[', optional(seq($._Value, repeat(seq(',', $._Value)), optional(','))), ']'),

    InlineTable: $ => seq('{', optional(seq($.Pair, repeat(seq(',', $.Pair)))), '}'),

    datetime: $ => /[0-9]{4}-[0-9]{2}-[0-9]{2}([Tt ][0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})?)?/,

    time: $ => /[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?/,

    integer: $ => /[+-]?(0x[0-9A-Fa-f_]+|0o[0-7_]+|0b[01_]+|[0-9][0-9_]*)/,

    float: $ => /[+-]?([0-9][0-9_]*(\.[0-9_]+)?([eE][+-]?[0-9_]+)?|inf|nan)/,

    bare: $ => /[A-Za-z0-9_-]+/,

    multiline: $ => /"""([^"\\]|\\(.|\n)|"[^"]|""[^"])*"""/,

    string: $ => /"([^"\\\n]|\\.)*"/,

    multiline_literal: $ => /'''([^']|'[^']|''[^'])*'''/,

    literal: $ => /'[^'\n]*'/,

    whitespace: $ => /\p{White_Space}+/,

    comment: $ => /#[^\n]*/,
  },
});
