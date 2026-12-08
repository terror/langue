pub mod syntax {
    include!(concat!(env!("OUT_DIR"), "/{{name}}.rs"));
}

pub use syntax::language;
