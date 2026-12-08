#[test]
fn fixtures() {
    let language = {{name}}::language();

    let fixture = include_str!("{{name}}.test")
        .parse::<langue::Fixture>()
        .unwrap();

    for case in &fixture.cases {
        assert_eq!(case.run(&language), Vec::new(), "{}", case.name);
    }
}
