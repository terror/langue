use {
  criterion::{Criterion, criterion_group, criterion_main},
  langue::{Analysis, Language, format},
  std::hint::black_box,
};

fn benchmarks(c: &mut Criterion) {
  let grammar = include_str!("../examples/lua.langue");

  let language = grammar.parse::<Language>().unwrap();

  let text = include_str!("../examples/lua.lua").repeat(250);

  c.bench_function("lex", |b| b.iter(|| language.lex(black_box(&text))));

  c.bench_function("parse", |b| b.iter(|| language.parse(black_box(&text))));

  c.bench_function("analyze", |b| {
    b.iter(|| Analysis::new(&language, black_box(&text)));
  });

  c.bench_function("format", |b| {
    b.iter(|| format(&language, black_box(&text)));
  });

  c.bench_function("compile", |b| {
    b.iter(|| black_box(grammar).parse::<Language>());
  });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
