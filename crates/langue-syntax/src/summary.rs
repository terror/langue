use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
  pub entry: Option<String>,
  pub kinds: Vec<String>,
  pub name: String,
  pub rules: Vec<RuleSummary>,
  pub tokens: Vec<TokenSummary>,
}

impl Summary {
  pub fn new(source: &str) -> Result<Self, Vec<Diagnostic>> {
    let grammar = Parser::parse(source)?;

    let kinds = grammar
      .kinds
      .iter()
      .map(|kind| kind.name.text.to_string())
      .collect();

    let rules = grammar
      .rules
      .iter()
      .map(|rule| RuleSummary {
        labels: rule.labels().into_iter().map(str::to_string).collect(),
        name: rule.name.text.to_string(),
      })
      .collect();

    let tokens = grammar
      .tokens
      .iter()
      .map(|token| TokenSummary {
        name: token.name.text.to_string(),
        pattern: token.regex.contents().to_string(),
        trivia: token.trivia,
      })
      .collect();

    Ok(Self {
      entry: grammar.entry().map(|rule| rule.name.text.to_string()),
      kinds,
      name: grammar.name.text.to_string(),
      rules,
      tokens,
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn new() {
    assert_eq!(
      Summary::new(
        "grammar foo; kind bar: hoisted; token baz = /qux/; trivia space = / /; Quux = Corge: baz | 'grault';"
      )
      .unwrap(),
      Summary {
        entry: Some("Quux".into()),
        kinds: vec!["bar".into()],
        name: "foo".into(),
        rules: vec![RuleSummary {
          labels: vec!["Corge".into()],
          name: "Quux".into(),
        }],
        tokens: vec![
          TokenSummary {
            name: "baz".into(),
            pattern: "qux".into(),
            trivia: false,
          },
          TokenSummary {
            name: "space".into(),
            pattern: " ".into(),
            trivia: true,
          },
        ],
      },
    );
  }
}
