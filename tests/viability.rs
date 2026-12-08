use super::*;

#[test]
fn long_prefix() {
  let example = EXAMPLES
    .iter()
    .find(|example| example.name == "lua")
    .unwrap();

  let sample = example.samples().next().unwrap();

  let prefix = format!("{}$", sample.repeat(300_000 / sample.len() + 1));

  let start = Instant::now();

  assert!(!Viability::new(example.language()).viable(&prefix));

  assert!(
    start.elapsed() < Duration::from_secs(10),
    "{:?}",
    start.elapsed()
  );
}
