#[test]
fn suite() {
    let markdown = include_str!("{{name}}.md")
        .parse::<langue::Markdown>()
        .unwrap();

    let grammar = include_str!("../{{name}}.langue");

    for (case, failures) in markdown.run(Some(grammar)) {
        assert_eq!(failures, Vec::new(), "{}", case.name);
    }
}
