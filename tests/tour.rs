use super::*;

#[allow(dead_code, unreachable_pub)]
mod lua {
  include!("backends/rust/lua/syntax.rs");
}

#[test]
fn tour() {
  use lua::{Binary, Call, ExprList, Local, Name, Number};

  let language = lua::language();

  let parse = language.parse(indoc! {"
    local width = 2
    print(width * 3)
  "});

  assert_eq!(parse.errors, Vec::new());

  let local = parse.syntax().descendants().find_map(Local::cast).unwrap();

  let width = local.names().unwrap().names().next().unwrap();

  let semantics = Semantics::new(language, &parse);

  let definition = semantics.definition(&width).unwrap();

  assert_eq!(
    (definition.kind(), definition.name(), definition.range()),
    ("variable", "width", 6..11),
  );

  let mut editor = SyntaxEditor::new(semantics.root());

  editor.delete(local);

  for reference in definition.references() {
    let name = Name::cast(reference.parent().unwrap()).unwrap();

    let sum =
      Binary::new(Number::new("1").unwrap(), "+", Number::new("1").unwrap())
        .unwrap();

    editor.replace(name, sum);
  }

  let mut text = semantics.root().to_string();

  for edit in editor.finish(language).unwrap().iter().rev() {
    edit.apply(&mut text);
  }

  assert_eq!(text, "print((1 + 1) * 3)\n");

  let args = ExprList::build()
    .exprs([Name::new("a").unwrap(), Name::new("b").unwrap()])
    .finish()
    .unwrap();

  let call = Call::build(Name::new("print").unwrap())
    .args(args)
    .finish()
    .unwrap();

  assert_eq!(call.syntax().to_string(), "print(a, b)");
}
