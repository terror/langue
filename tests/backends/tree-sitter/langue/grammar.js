module.exports = grammar({
  name: 'langue',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  conflicts: $ => [
    [$.Element],
  ],

  word: $ => $.name,

  rules: {
    source_file: $ => $.File,

    File: $ => seq($.Header, repeat($._Item)),

    Header: $ => seq('grammar', $.name, ';'),

    _Item: $ => choice($.Kind, $.Mode, $.Token, $.Rule),

    Kind: $ => seq('kind', field('name', $.name), ':', field('visibility', choice('hoisted', 'sequential')), field('annotations', repeat($.Annotation)), ';'),

    Mode: $ => seq('mode', field('name', $.name), ';'),

    Token: $ => seq(choice('token', 'trivia'), field('name', $.name), '=', field('regex', $.regex), field('annotations', repeat($.Annotation)), ';'),

    Rule: $ => seq(field('name', $.name), field('annotations', repeat($.Annotation)), '=', optional('|'), $.Alternative, repeat(seq('|', $.Alternative)), ';'),

    Alternative: $ => repeat1($.Element),

    Element: $ => seq(repeat(seq($.name, ':')), field('item', $._Primary), field('operator', optional(choice('*', '+', '?'))), field('annotations', repeat($.Annotation))),

    _Primary: $ => choice($.Reference, $.Literal, $.Group),

    Annotation: $ => choice($.annotation, seq($.annotation_call, $.Argument, repeat(seq(',', $.Argument)), ')')),

    Argument: $ => seq(choice($.name, $.number), repeat(seq('|', choice($.name, $.number)))),

    Reference: $ => $.name,

    Literal: $ => $.literal,

    Group: $ => seq('(', optional('|'), $.Alternative, repeat(seq('|', $.Alternative)), ')'),

    name: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    annotation: $ => /@[A-Za-z_][A-Za-z0-9_]*/,

    annotation_call: $ => /@[A-Za-z_][A-Za-z0-9_]*\(/,

    literal: $ => /'([^'\\\n]|\\.)*'/,

    regex: $ => /\/([^\/\\\n]|\\.)+\//,

    number: $ => /[0-9]+/,

    whitespace: $ => /\p{White_Space}+/,

    comment: $ => /\/\/[^\n]*/,
  },
});
