module.exports = grammar({
  name: 'json',

  extras: $ => [
    $.whitespace,
  ],

  rules: {
    source_file: $ => $._Value,

    _Value: $ => choice($.Object, $.Array, $.String, $.Number, $.True, $.False, $.Null),

    MemberList: $ => seq($.Member, repeat(seq(',', $.Member))),

    Member: $ => seq(field('key', $.string), ':', field('value', $._Value)),

    ElementList: $ => seq($._Value, repeat(seq(',', $._Value))),

    Object: $ => seq('{', field('members', optional($.MemberList)), '}'),

    Array: $ => seq('[', field('elements', optional($.ElementList)), ']'),

    String: $ => $.string,

    Number: $ => $.number,

    True: $ => prec(0, 'true'),

    False: $ => prec(0, 'false'),

    Null: $ => prec(0, 'null'),

    string: $ => /"([^"\\]|\\.)*"/,

    number: $ => /-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/,

    whitespace: $ => /\p{White_Space}+/,
  },
});
