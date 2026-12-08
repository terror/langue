use super::*;

const MASK_INTERVAL: usize = 8;

const VOCABULARY: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Violation {
  Chunking,
  Completion,
  Mask,
  Prefix,
}

fn check(
  language: &Language,
  tokens: &[Vec<u8>],
  text: &str,
) -> Option<Violation> {
  let vocabulary = Vocabulary::new(tokens);

  let mut decoder = Decoder::new(language, &vocabulary)?;

  let viability = Viability::new(language);

  let valid = language.parse(text).errors.is_empty();

  let boundaries = text
    .char_indices()
    .map(|(index, _)| index)
    .skip(1)
    .chain([text.len()])
    .collect::<Vec<usize>>();

  let mut start = 0;

  for (step, end) in boundaries.into_iter().enumerate() {
    if step % MASK_INTERVAL == 0 && !mask(&decoder, tokens) {
      return Some(Violation::Mask);
    }

    let accepted = decoder.push(&text.as_bytes()[start..end]);

    if accepted != viability.viable(&text[..end]) || (valid && !accepted) {
      return Some(Violation::Prefix);
    }

    if !accepted {
      return None;
    }

    start = end;
  }

  if decoder.complete() != valid {
    return Some(Violation::Completion);
  }

  let mut whole = Decoder::new(language, &vocabulary)?;

  if !whole.push(text.as_bytes()) || whole.complete() != valid {
    return Some(Violation::Chunking);
  }

  None
}

fn mask(decoder: &Decoder, tokens: &[Vec<u8>]) -> bool {
  decoder
    .mask()
    .into_iter()
    .zip(tokens)
    .all(|(allowed, token)| decoder.clone().push(token) == allowed)
}

fn tokens(rng: &mut fastrand::Rng, texts: &[String]) -> Vec<Vec<u8>> {
  let texts = texts
    .iter()
    .filter(|text| !text.is_empty())
    .collect::<Vec<&String>>();

  if texts.is_empty() {
    return Vec::new();
  }

  let mut tokens = (0..VOCABULARY)
    .map(|_| {
      let text = texts[rng.usize(..texts.len())].as_bytes();
      let start = rng.usize(..text.len());
      let end = (start + rng.usize(1..=8)).min(text.len());
      text[start..end].to_vec()
    })
    .collect::<Vec<Vec<u8>>>();

  tokens.sort();
  tokens.dedup();
  tokens
}

#[test]
#[ignore = "decodes sampled texts and mutants"]
fn decoding() {
  let seed = env::var("DECODING_SEED")
    .map_or_else(|_| fastrand::u64(..), |seed| seed.parse::<u64>().unwrap());

  let count = env::var("DECODING_SAMPLES")
    .map_or(100, |count| count.parse::<usize>().unwrap());

  eprintln!("seed {seed}, {count} samples per grammar");

  let subjects = differential::subjects();

  let violations = thread::scope(|scope| {
    subjects
      .iter()
      .map(|subject| {
        scope.spawn(move || {
          let language = &subject.language;

          let mut rng = fastrand::Rng::with_seed(seed);

          let texts = differential::texts(subject, seed, count, &mut rng);

          let tokens = tokens(&mut rng, &texts);

          let mut violations = Vec::new();

          for text in &texts {
            let Some(violation) = check(language, &tokens, text) else {
              continue;
            };

            let reduced = Reducer::new(language).reduce(text, |text| {
              check(language, &tokens, text) == Some(violation)
            });

            violations
              .push(format!("{} {violation:?}: {reduced:?}", subject.name));
          }

          violations.sort();
          violations.dedup();
          violations
        })
      })
      .collect::<Vec<thread::ScopedJoinHandle<Vec<String>>>>()
      .into_iter()
      .flat_map(|handle| handle.join().unwrap())
      .collect::<Vec<String>>()
  });

  assert_eq!(violations, Vec::<String>::new(), "seed {seed}");
}
