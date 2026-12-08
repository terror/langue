module.exports = grammar({
  name: 'graphql',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  word: $ => $.name,

  rules: {
    source_file: $ => optional($.Document),

    Document: $ => repeat1($._Definition),

    _Definition: $ => choice($.Schema, $.Scalar, $.Object, $.Interface, $.Union, $.Enum, $.Input),

    OperationType: $ => seq(field('operation', $.name), ':', field('type', $.name)),

    Implements: $ => seq('implements', optional('&'), $.name, repeat(seq('&', $.name))),

    UnionMembers: $ => seq($.name, repeat(seq('|', $.name))),

    FieldDefinition: $ => seq(field('name', $.name), field('arguments', optional($.Arguments)), ':', field('type', $._Type)),

    Arguments: $ => seq('(', repeat($.InputValue), ')'),

    InputValue: $ => seq(field('name', $.name), ':', field('type', $._Type), optional(seq('=', field('default', $._Value)))),

    _Type: $ => choice($.ListType, $.NamedType),

    _Value: $ => choice($.String, $.Number, $.True, $.False, $.Null, $.EnumValue, $.List, $.ObjectValue),

    ObjectField: $ => seq(field('name', $.name), ':', field('value', $._Value)),

    Schema: $ => seq('schema', '{', field('operations', repeat($.OperationType)), '}'),

    Scalar: $ => seq('scalar', field('name', $.name)),

    Object: $ => seq('type', field('name', $.name), field('interfaces', optional($.Implements)), '{', field('fields', repeat($.FieldDefinition)), '}'),

    Interface: $ => seq('interface', field('name', $.name), field('interfaces', optional($.Implements)), '{', field('fields', repeat($.FieldDefinition)), '}'),

    Union: $ => seq('union', field('name', $.name), '=', optional('|'), field('members', $.UnionMembers)),

    Enum: $ => seq('enum', field('name', $.name), '{', field('values', repeat($.name)), '}'),

    Input: $ => seq('input', field('name', $.name), '{', field('fields', repeat($.InputValue)), '}'),

    ListType: $ => seq('[', field('item', $._Type), ']', optional('!')),

    NamedType: $ => seq($.name, optional('!')),

    String: $ => $.string,

    Number: $ => $.number,

    True: $ => prec(0, 'true'),

    False: $ => prec(0, 'false'),

    Null: $ => prec(0, 'null'),

    EnumValue: $ => $.name,

    List: $ => seq('[', repeat($._Value), ']'),

    ObjectValue: $ => seq('{', repeat($.ObjectField), '}'),

    name: $ => /[_A-Za-z][_0-9A-Za-z]*/,

    string: $ => /"([^"\\]|\\.)*"/,

    number: $ => /-?[0-9]+(\.[0-9]+)?/,

    whitespace: $ => /[\p{White_Space},]+/,

    comment: $ => /#[^\n]*/,
  },
});
