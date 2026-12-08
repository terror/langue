module.exports = grammar({
  name: 'lua',

  extras: $ => [
    $.whitespace,
    $.comment,
  ],

  conflicts: $ => [
    [$.NameList],
  ],

  word: $ => $.name,

  reserved: {
    global: $ => [
      'local',
      'function',
      'end',
      'if',
      'then',
      'elseif',
      'else',
      'while',
      'do',
      'repeat',
      'until',
      'for',
      'in',
      'break',
      'return',
      'or',
      'and',
      'not',
      'nil',
      'true',
      'false',
    ],
  },

  rules: {
    source_file: $ => optional($._Chunk),

    _Chunk: $ => $.Block,

    Block: $ => choice(seq(repeat1($._Stat), optional($.Return)), $.Return),

    _Stat: $ => choice($.Local, $.LocalFunction, $.Function, $.If, $.While, $.Repeat, $.For, $.Do, $.Break, $.ExprStat, ';'),

    Local: $ => seq('local', field('names', $.NameList), optional(seq('=', field('values', $.ExprList)))),

    LocalFunction: $ => seq('local', 'function', field('name', $.name), field('body', $.FuncBody)),

    Function: $ => seq('function', field('name', $.name), repeat(seq('.', $.name)), optional(seq(':', $.name)), field('body', $.FuncBody)),

    FuncBody: $ => seq('(', field('params', optional($.ParamList)), ')', field('body', optional($.Block)), 'end'),

    ParamList: $ => choice(seq($.NameList, optional(seq(',', '...'))), '...'),

    If: $ => seq('if', field('condition', $._Expr), 'then', field('body', optional($.Block)), repeat($.ElseIf), optional($.Else), 'end'),

    ElseIf: $ => seq('elseif', field('condition', $._Expr), 'then', field('body', optional($.Block))),

    Else: $ => seq('else', field('body', optional($.Block))),

    While: $ => seq('while', field('condition', $._Expr), 'do', field('body', optional($.Block)), 'end'),

    Repeat: $ => seq('repeat', field('body', optional($.Block)), 'until', field('condition', $._Expr)),

    For: $ => seq('for', field('names', $.NameList), choice(seq('=', field('start', $._Expr), ',', field('stop', $._Expr), optional(seq(',', field('step', $._Expr)))), seq('in', field('iterators', $.ExprList))), 'do', field('body', optional($.Block)), 'end'),

    Do: $ => seq('do', field('body', optional($.Block)), 'end'),

    Break: $ => prec(0, 'break'),

    ExprStat: $ => seq(field('targets', $.ExprList), optional(seq('=', field('values', $.ExprList)))),

    Return: $ => seq('return', field('values', optional($.ExprList)), optional(';')),

    NameList: $ => seq($.name, repeat(seq(',', $.name))),

    ExprList: $ => seq($._Expr, repeat(seq(',', $._Expr))),

    _Expr: $ => choice($.Binary, $.Unary, $.Call, $.Method, $.Index, $.Member, $.Name, $.Number, $.String, $.Nil, $.True, $.False, $.Vararg, $.Lambda, $.Table, $.Paren),

    FieldList: $ => seq($._Field, repeat(seq(',', $._Field))),

    _Field: $ => choice($.Computed, $.Keyed, $.Positional),

    Binary: $ => choice(prec.left(1, seq(field('lhs', $._Expr), field('op', 'or'), field('rhs', $._Expr))), prec.left(2, seq(field('lhs', $._Expr), field('op', 'and'), field('rhs', $._Expr))), prec.left(3, seq(field('lhs', $._Expr), field('op', choice('<', '>', '<=', '>=', '==', '~=')), field('rhs', $._Expr))), prec.right(4, seq(field('lhs', $._Expr), field('op', '..'), field('rhs', $._Expr))), prec.left(5, seq(field('lhs', $._Expr), field('op', choice('+', '-')), field('rhs', $._Expr))), prec.left(6, seq(field('lhs', $._Expr), field('op', choice('*', '/', '%')), field('rhs', $._Expr))), prec.right(8, seq(field('lhs', $._Expr), field('op', '^'), field('rhs', $._Expr)))),

    Unary: $ => prec.right(7, seq(field('op', choice('not', '-', '#')), field('operand', $._Expr))),

    Call: $ => prec.left(9, seq(field('callee', $._Expr), '(', field('args', optional($.ExprList)), ')')),

    Method: $ => prec.left(9, seq(field('receiver', $._Expr), ':', field('method', $.name), '(', field('args', optional($.ExprList)), ')')),

    Index: $ => prec.left(9, seq(field('target', $._Expr), '[', field('key', $._Expr), ']')),

    Member: $ => prec.left(9, seq(field('target', $._Expr), '.', field('field', $.name))),

    Name: $ => $.name,

    Number: $ => $.number,

    String: $ => $.string,

    Nil: $ => prec(0, 'nil'),

    True: $ => prec(0, 'true'),

    False: $ => prec(0, 'false'),

    Vararg: $ => prec(0, '...'),

    Lambda: $ => seq('function', field('body', $.FuncBody)),

    Table: $ => seq('{', field('fields', optional($.FieldList)), '}'),

    Paren: $ => seq('(', $._Expr, ')'),

    Computed: $ => seq('[', field('key', $._Expr), ']', '=', field('value', $._Expr)),

    Keyed: $ => seq(field('key', $.name), '=', field('value', $._Expr)),

    Positional: $ => field('value', $._Expr),

    name: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    number: $ => /[0-9]+(\.[0-9]+)?/,

    string: $ => /"([^"\\]|\\.)*"/,

    whitespace: $ => /\p{White_Space}+/,

    comment: $ => /--[^\n]*/,
  },
});
