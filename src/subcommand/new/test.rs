#[test]
fn example() {
    let text = include_str!("../example.{{name}}");

    let language = {{name}}::language();

    assert_eq!(langue::Analysis::new(&language, text).diagnostics, Vec::new());

    assert_eq!(langue::format(&language, text), Ok(text.to_owned()));
}
