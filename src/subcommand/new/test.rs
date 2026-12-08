#[test]
fn example() {
    let text = include_str!("../example.{{name}}");

    let language = {{name}}::language();

    assert_eq!(language.analyze(text).diagnostics, Vec::new());

    assert_eq!(language.format(text), Ok(text.to_owned()));
}
