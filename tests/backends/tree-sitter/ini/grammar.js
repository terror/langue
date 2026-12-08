module.exports = grammar({
  name: 'ini',

  extras: $ => [
    $.whitespace,
    $.blank,
    $.comment,
  ],

  rules: {
    source_file: $ => optional($.File),

    File: $ => repeat1($._Item),

    _Item: $ => choice($.Section, $.Property),

    Section: $ => seq('[', field('name', $.name), ']'),

    Property: $ => seq(field('key', $.name), $.equals, field('value', optional($.text)), optional($.end)),

    name: $ => /[^\p{White_Space}=\[\];#]+/,

    equals: $ => /=/,

    text: $ => /[^ \t\n][^\n]*/,

    end: $ => /\n/,

    whitespace: $ => /\p{White_Space}+/,

    blank: $ => /[ \t]+/,

    comment: $ => /[;#][^\n]*/,
  },
});
