use {
  super::*,
  std::{
    process::Output,
    time::{Duration, Instant},
  },
};

const EXPECTED: &[(Option<&str>, Engine, Expected)] =
  &[(Some("toml"), Engine::Lark, Expected::Approximate)];

const FIXTURES: &[(&str, &str, &[&str])] = &[(
  "trivia-prefix",
  indoc! {r"
    grammar foo;

    layout indent: indent;
    layout dedent: dedent;
    layout newline: newline;

    token name = /[a-z]+/;
    token pragma = /#[a-z]*!!/;
    token bang = /!/;
    trivia whitespace = /[ \n]+/;
    trivia comment = /#[a-z]*/;

    File = Line*;

    Line = name newline (indent Line+ dedent)? | pragma newline | bang newline;
  "},
  &["a\n #b!\n", "a\n #b!!\n  c\n"],
)];

const LARK: &str = indoc! {r#"
  import signal, sys
  from lark import Lark
  from lark.exceptions import LarkError

  def timeout(*_):
      raise TimeoutError()

  signal.signal(signal.SIGALRM, timeout)

  parser = Lark(open(sys.argv[1], encoding="utf-8").read())

  for path in sys.argv[2:]:
      signal.alarm(5)
      try:
          parser.parse(open(path, encoding="utf-8").read())
          print("accept")
      except LarkError:
          print("reject")
      except (RecursionError, TimeoutError):
          print("unknown")
      finally:
          signal.alarm(0)
"#};

const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(
  Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, strum::EnumIter,
)]
enum Engine {
  Gbnf,
  Lark,
  TreeSitter,
}

impl Engine {
  fn available(self) -> bool {
    self.program().is_some()
  }

  fn backend(self) -> Backend {
    match self {
      Self::Gbnf => Backend::Gbnf,
      Self::Lark => Backend::Lark,
      Self::TreeSitter => Backend::TreeSitter,
    }
  }

  fn program(self) -> Option<Vec<&'static str>> {
    let candidates = match self {
      Self::Gbnf => {
        vec![vec!["test-gbnf-validator"], vec!["llama-gbnf-validator"]]
      }
      Self::Lark => vec![
        vec!["python3"],
        vec!["uv", "run", "--quiet", "--with", "lark", "python3"],
      ],
      Self::TreeSitter => vec![vec!["tree-sitter"]],
    };

    let probe = match self {
      Self::Gbnf => Vec::new(),
      Self::Lark => vec!["-c", "import lark"],
      Self::TreeSitter => vec!["--version"],
    };

    candidates.into_iter().find(|candidate| {
      let output = Command::new(candidate[0])
        .args(&candidate[1..])
        .args(&probe)
        .output();

      match self {
        Self::Gbnf => output.is_ok(),
        Self::Lark | Self::TreeSitter => {
          output.is_ok_and(|output| output.status.success())
        }
      }
    })
  }

  fn verdicts(
    self,
    directory: &Path,
    artifacts: &[Artifact],
    inputs: &[PathBuf],
  ) -> Vec<Option<bool>> {
    let program = self.program().unwrap();

    let command = || {
      let mut command = Command::new(program[0]);
      command.args(&program[1..]);
      command
    };

    match self {
      Self::Gbnf => {
        let grammar = directory.join(&artifacts[0].path);

        let validate = |input: &PathBuf| {
          let output = run(command().arg(&grammar).arg(input))?;

          let stdout = String::from_utf8(output.stdout).unwrap();

          if stdout.starts_with("Input string is valid") {
            Some(true)
          } else if stdout.starts_with("Input string is invalid") {
            Some(false)
          } else {
            panic!("{stdout}")
          }
        };

        let threads = thread::available_parallelism().map_or(1, usize::from);

        thread::scope(|scope| {
          inputs
            .chunks(inputs.len().div_ceil(threads).max(1))
            .map(|chunk| {
              scope.spawn(|| chunk.iter().map(validate).collect::<Vec<_>>())
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|handle| handle.join().unwrap())
            .collect()
        })
      }
      Self::Lark => {
        let output = command()
          .arg("-c")
          .arg(LARK)
          .arg(directory.join(&artifacts[0].path))
          .args(inputs)
          .output()
          .unwrap();

        assert!(
          output.status.success(),
          "{}",
          str::from_utf8(&output.stderr).unwrap(),
        );

        String::from_utf8(output.stdout)
          .unwrap()
          .lines()
          .map(|line| match line {
            "accept" => Some(true),
            "reject" => Some(false),
            _ => None,
          })
          .collect()
      }
      Self::TreeSitter => {
        let output = command()
          .arg("generate")
          .current_dir(directory)
          .output()
          .unwrap();

        assert!(
          output.status.success(),
          "{}",
          str::from_utf8(&output.stderr).unwrap(),
        );

        let output = command()
          .args(["parse", "--quiet", "--json-summary", "--grammar-path"])
          .arg(directory)
          .args(inputs)
          .output()
          .unwrap();

        let stdout = String::from_utf8(output.stdout).unwrap();

        let summary = serde_json::from_str::<Value>(
          &stdout[stdout.find("\n{\n").map_or(0, |start| start + 1)..],
        )
        .unwrap();

        summary["parse_summaries"]
          .as_array()
          .unwrap()
          .iter()
          .map(|summary| summary["successful"].as_bool())
          .collect()
      }
    }
  }
}

#[derive(Clone, Copy, Debug)]
enum Expected {
  Approximate,
}

#[derive(Debug)]
struct Disagreement {
  engine: Engine,
  example: &'static str,
  langue: bool,
  text: String,
}

pub(crate) struct Subject {
  grammar: &'static str,
  pub(crate) language: Language,
  pub(crate) name: &'static str,
  samples: Vec<String>,
}

fn run(command: &mut Command) -> Option<Output> {
  let mut child = command.stdout(Stdio::piped()).spawn().unwrap();

  let start = Instant::now();

  while child.try_wait().unwrap().is_none() {
    if start.elapsed() > TIMEOUT {
      child.kill().unwrap();
      child.wait().unwrap();
      return None;
    }

    thread::sleep(Duration::from_millis(1));
  }

  Some(child.wait_with_output().unwrap())
}

pub(crate) fn mutate(rng: &mut fastrand::Rng, text: &str) -> String {
  let mut chars = text.chars().collect::<Vec<char>>();

  let start = rng.usize(..chars.len());

  let end = (start + rng.usize(1..=4)).min(chars.len());

  match rng.u8(..3) {
    0 => {
      chars.drain(start..end);
    }
    1 => {
      let slice = chars[start..end].to_vec();
      let at = rng.usize(..=chars.len());
      chars.splice(at..at, slice);
    }
    _ => {
      let character = chars[rng.usize(..chars.len())];
      chars.insert(rng.usize(..=chars.len()), character);
    }
  }

  chars.into_iter().collect()
}

pub(crate) fn subjects() -> Vec<Subject> {
  let examples = EXAMPLES.iter().map(|example| Subject {
    grammar: example.grammar(),
    language: example.grammar().parse::<Language>().unwrap(),
    name: example.name,
    samples: example.samples().collect(),
  });

  let fixtures = FIXTURES.iter().map(|(name, grammar, samples)| Subject {
    grammar,
    language: grammar.parse::<Language>().unwrap(),
    name,
    samples: samples.iter().map(ToString::to_string).collect(),
  });

  examples.chain(fixtures).collect()
}

pub(crate) fn texts(
  subject: &Subject,
  seed: u64,
  count: usize,
  rng: &mut fastrand::Rng,
) -> Vec<String> {
  let samples = Sampler::new(&subject.language, seed, 8)
    .samples(count)
    .into_iter()
    .chain(subject.samples.iter().cloned())
    .collect::<Vec<String>>();

  let mutations = samples
    .iter()
    .filter(|sample| !sample.is_empty())
    .map(|sample| mutate(rng, sample))
    .collect::<Vec<String>>();

  samples.into_iter().chain(mutations).collect()
}

fn unexpected(disagreements: &mut [Disagreement]) -> Vec<String> {
  disagreements.sort_by_key(|disagreement| disagreement.text.len());

  let mut shown = BTreeSet::new();

  let mut unexpected = Vec::new();

  for disagreement in disagreements.iter() {
    let key = (
      disagreement.example,
      disagreement.engine,
      disagreement.langue,
    );

    if !shown.insert(key) {
      continue;
    }

    let expected = EXPECTED.iter().find_map(|(example, engine, expected)| {
      (example.is_none_or(|example| example == disagreement.example)
        && *engine == disagreement.engine
        && !disagreement.langue)
        .then_some(*expected)
    });

    let message = format!(
      "{} {:?}: langue {} {:?}",
      disagreement.example,
      disagreement.engine,
      if disagreement.langue {
        "accepts"
      } else {
        "rejects"
      },
      disagreement.text,
    );

    if let Some(expected) = expected {
      eprintln!("expected {expected:?}: {message}");
    } else {
      eprintln!("{message}");
      unexpected.push(message);
    }
  }

  unexpected
}

fn write_inputs(root: &Path, texts: &[String]) -> Vec<PathBuf> {
  let directory = root.join("inputs");

  fs::create_dir_all(&directory).unwrap();

  texts
    .iter()
    .enumerate()
    .map(|(index, text)| {
      let path = directory.join(index.to_string());
      fs::write(&path, text).unwrap();
      path
    })
    .collect()
}

#[test]
#[ignore = "runs exported grammars through external parsers"]
fn differential() {
  let seed = env::var("DIFFERENTIAL_SEED")
    .map_or_else(|_| fastrand::u64(..), |seed| seed.parse::<u64>().unwrap());

  let count = env::var("DIFFERENTIAL_SAMPLES")
    .map_or(100, |count| count.parse::<usize>().unwrap());

  eprintln!("seed {seed}, {count} samples per grammar");

  let mut rng = fastrand::Rng::with_seed(seed);

  let tempdir = TempDir::new().unwrap();

  let mut disagreements = Vec::new();

  for subject in subjects() {
    let texts = texts(&subject, seed, count, &mut rng);

    let root = tempdir.path().join(subject.name);

    let inputs = write_inputs(&root, &texts);

    let accepted = texts
      .iter()
      .map(|text| subject.language.parse(text).errors.is_empty())
      .collect::<Vec<bool>>();

    for engine in Engine::iter() {
      let Ok(artifacts) = engine.backend().generate(subject.grammar, None)
      else {
        eprintln!("{} {engine:?}: export unsupported", subject.name);
        continue;
      };

      if !engine.available() {
        eprintln!("{} {engine:?}: not installed", subject.name);
        continue;
      }

      let directory = root.join(format!("{engine:?}"));

      for artifact in &artifacts {
        let path = directory.join(&artifact.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &artifact.contents).unwrap();
      }

      let verdicts = engine.verdicts(&directory, &artifacts, &inputs);

      assert_eq!(verdicts.len(), texts.len());

      let mut agreed = 0;

      let mut unknown = 0;

      for ((text, langue), verdict) in texts.iter().zip(&accepted).zip(verdicts)
      {
        match verdict {
          Some(verdict) if verdict == *langue => agreed += 1,
          Some(_) => disagreements.push(Disagreement {
            engine,
            example: subject.name,
            langue: *langue,
            text: text.clone(),
          }),
          None => unknown += 1,
        }
      }

      eprintln!(
        "{} {engine:?}: {agreed} agree, {} disagree, {unknown} unknown",
        subject.name,
        texts.len() - agreed - unknown,
      );
    }
  }

  assert_eq!(
    unexpected(&mut disagreements),
    Vec::<String>::new(),
    "seed {seed}",
  );
}
