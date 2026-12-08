pub mod syntax {
    include!(concat!(env!("OUT_DIR"), "/{{name}}.rs"));
}

pub fn language() -> langue::Language {
    include_str!("../{{name}}.langue")
        .parse::<langue::Language>()
        .unwrap()
}
