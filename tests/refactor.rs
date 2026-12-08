use super::*;

#[test]
fn extract() {
  #[track_caller]
  fn case(name: &str, text: &str, selection: &str, expected: &str) {
    let language = EXAMPLES
      .iter()
      .find(|example| example.name == name)
      .unwrap()
      .language();

    let parse = language.parse(text);

    let start = text.find(selection).unwrap();

    let edits = Semantics::new(language, &parse)
      .extract(start..start + selection.len(), "foo")
      .unwrap();

    let mut text = text.to_owned();

    for edit in edits.iter().rev() {
      edit.apply(&mut text);
    }

    assert_eq!(text, expected);
  }

  case(
    "struk",
    "fn main() {\n  let a = 1;\n  return a + 2;\n}\n",
    "a + 2",
    "fn main() {\n  let a = 1;\n  let foo = a + 2;\n  return foo;\n}\n",
  );
  case(
    "lua",
    "local a = 1\nprint(a + 2)\n",
    "a + 2",
    "local a = 1\nlocal foo = a + 2\nprint(foo)\n",
  );
  case(
    "just",
    "a := 'b'\nc := a + 'd'\n",
    "a + 'd'",
    "a := 'b'\nfoo := a + 'd'\nc := foo\n",
  );
}
