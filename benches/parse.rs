use {
  criterion::{Criterion, Throughput, criterion_group, criterion_main},
  langue::{Analysis, Language, format},
  std::hint::black_box,
};

fn bench(c: &mut Criterion, name: &str, grammar: &str, text: &str) {
  let language = grammar.parse::<Language>().unwrap();

  let mut group = c.benchmark_group(name);

  group.throughput(Throughput::Bytes(text.len().try_into().unwrap()));

  group.bench_function("lex", |b| b.iter(|| language.lex(black_box(text))));

  group.bench_function("parse", |b| {
    b.iter(|| language.parse(black_box(text)));
  });

  group.bench_function("analyze", |b| {
    b.iter(|| Analysis::new(&language, black_box(text)));
  });

  group.bench_function("format", |b| {
    b.iter(|| format(&language, black_box(text)));
  });

  group.finish();
}

fn benchmarks(c: &mut Criterion) {
  let json = include_str!("../examples/json.json");

  let json = format!("[\n{}]\n", vec![json; 2500].join(",\n"));

  bench(c, "json", include_str!("../examples/json.langue"), &json);

  let lua = include_str!("../examples/lua.lua").repeat(240);

  bench(c, "lua", include_str!("../examples/lua.langue"), &lua);

  let modules = (0..715)
    .map(|i| {
      include_str!("../examples/modules.mod")
        .replace("geometry", &format!("geometry{i}"))
        .replace("side", &format!("side{i}"))
    })
    .collect::<String>();

  bench(
    c,
    "modules",
    include_str!("../examples/modules.langue"),
    &modules,
  );

  let grammar = include_str!("../examples/lua.langue");

  c.bench_function("compile", |b| {
    b.iter(|| black_box(grammar).parse::<Language>());
  });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
