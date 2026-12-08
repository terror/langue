use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct RustConstructor<'src> {
  pub(crate) parts: Vec<RustPart<'src>>,
}

impl RustConstructor<'_> {
  fn arguments(&self) -> Vec<String> {
    self
      .parts
      .iter()
      .filter_map(|part| match part {
        RustPart::Required(parameter) => Some(parameter.argument()),
        _ => None,
      })
      .collect()
  }

  fn build(&self, name: &str) -> String {
    let arguments = self.arguments();

    let signature = if arguments.is_empty() {
      format!("  pub fn build() -> {name}Builder {{\n")
    } else {
      let arguments = arguments
        .iter()
        .map(|argument| format!("    {argument},\n"))
        .collect::<Vec<String>>()
        .concat();

      format!("  pub fn build(\n{arguments}  ) -> {name}Builder {{\n")
    };

    let fields = self
      .fields()
      .into_iter()
      .map(|(field, _, value)| format!("      {field}: {value},\n"))
      .collect::<Vec<String>>()
      .concat();

    format!(
      "\n  #[must_use]\n{signature}    {name}Builder {{\n{fields}    }}\n  }}\n"
    )
  }

  pub(crate) fn builder(&self, name: &str) -> String {
    let fields = self
      .fields()
      .into_iter()
      .map(|(field, kind, _)| format!("  {field}: {kind},\n"))
      .collect::<Vec<String>>()
      .concat();

    let mut methods = self.setters();

    methods.push(("finish".into(), self.finish(name)));

    methods.sort();

    let methods = methods
      .into_iter()
      .map(|(_, method)| method)
      .collect::<Vec<String>>()
      .concat();

    format!(
      "\n#[derive(Clone, Debug)]\npub struct {name}Builder {{\n{fields}}}\n\nimpl {name}Builder {{{methods}}}\n"
    )
  }

  fn constructor(&self) -> String {
    let words = self
      .parts
      .iter()
      .map(|part| match part {
        RustPart::Literal(text) => text.clone(),
        RustPart::Optional { parameter, .. }
        | RustPart::Repeated { parameter, .. }
        | RustPart::Required(parameter) => format!("${}", parameter.name),
      })
      .collect::<Vec<String>>();

    let arguments = self
      .arguments()
      .iter()
      .map(|argument| format!("    {argument},\n"))
      .collect::<Vec<String>>()
      .concat();

    let splices = self
      .parts
      .iter()
      .filter_map(|part| match part {
        RustPart::Required(parameter) => Some(format!(
          "        ({}, {}),\n",
          quote(&parameter.name, '"'),
          parameter.splice(&parameter.name),
        )),
        _ => None,
      })
      .collect::<Vec<String>>()
      .concat();

    format!(
      "\n  #[must_use]\n  pub fn new(\n{arguments}  ) -> Option<Self> {{\n    Self::quote(\n      {},\n      &[\n{splices}      ],\n    )\n  }}\n",
      quote(&spaced(&words), '"'),
    )
  }

  fn fields(&self) -> Vec<(String, &'static str, String)> {
    let mut fields = self
      .parts
      .iter()
      .filter_map(|part| match part {
        RustPart::Literal(_) => None,
        RustPart::Optional { parameter, .. } => Some((
          parameter.name.clone(),
          "Option<::std::string::String>",
          "None".into(),
        )),
        RustPart::Repeated { parameter, .. } => Some((
          parameter.name.clone(),
          "Vec<::std::string::String>",
          "Vec::new()".into(),
        )),
        RustPart::Required(parameter) => Some((
          parameter.name.clone(),
          "::std::string::String",
          parameter.splice(&parameter.name),
        )),
      })
      .collect::<Vec<(String, &str, String)>>();

    fields.sort();

    fields
  }

  fn finish(&self, name: &str) -> String {
    let mut body = String::new();

    for part in &self.parts {
      let lines = match part {
        RustPart::Literal(text) => Self::word(text),
        RustPart::Optional {
          after,
          before,
          parameter,
        } => {
          let words = |words: &[String]| {
            words
              .iter()
              .map(|word| format!("  {}", Self::word(word)))
              .collect::<Vec<String>>()
              .concat()
          };

          format!(
            "    if let Some(value) = self.{field} {{\n{before}      words.push(\"${field}\".into());\n      splices.push((\"{field}\".into(), value));\n{after}    }}\n",
            field = parameter.name,
            before = words(before),
            after = words(after),
          )
        }
        RustPart::Repeated {
          parameter,
          separator,
        } => {
          let separator = separator.as_ref().map_or(String::new(), |separator| {
            format!(
              "      if index > 0 {{\n        words.push({}.into());\n      }}\n\n",
              quote(separator, '"'),
            )
          });

          format!(
            "    for (index, value) in self.{field}.into_iter().enumerate() {{\n{separator}      let name = format!(\"{field}{{index}}\");\n\n      words.push(format!(\"${{name}}\"));\n\n      splices.push((name, value));\n    }}\n",
            field = parameter.name,
          )
        }
        RustPart::Required(parameter) => format!(
          "    words.push(\"${field}\".into());\n    splices.push((\"{field}\".into(), self.{field}));\n",
          field = parameter.name,
        ),
      };

      body.push_str(&lines);
    }

    format!(
      "\n  #[must_use]\n  pub fn finish(self) -> Option<{name}> {{\n    let mut words = Vec::<::std::string::String>::new();\n\n    let mut splices =\n      Vec::<(::std::string::String, ::std::string::String)>::new();\n\n{body}\n    let splices = splices\n      .iter()\n      .map(|(name, value)| (name.as_str(), value.clone()))\n      .collect::<Vec<(&str, ::std::string::String)>>();\n\n    {name}::quote(&::langue::spaced(&words), &splices)\n  }}\n"
    )
  }

  pub(crate) fn flat(&self) -> bool {
    self
      .parts
      .iter()
      .all(|part| matches!(part, RustPart::Literal(_) | RustPart::Required(_)))
  }

  pub(crate) fn method(&self, name: &str) -> (&'static str, String) {
    if self.flat() {
      ("new", self.constructor())
    } else {
      ("build", self.build(name))
    }
  }

  fn setters(&self) -> Vec<(String, String)> {
    self
      .parts
      .iter()
      .filter_map(|part| match part {
        RustPart::Optional { parameter, .. } => Some((
          parameter.name.clone(),
          format!(
            "\n  #[must_use]\n  pub fn {field}(mut self, {argument}) -> Self {{\n    self.{field} = Some({splice});\n    self\n  }}\n",
            field = parameter.name,
            argument = parameter.argument(),
            splice = parameter.splice(&parameter.name),
          ),
        )),
        RustPart::Repeated { parameter, .. } => Some((
          parameter.name.clone(),
          format!(
            "\n  #[must_use]\n  pub fn {field}(mut self, {items}) -> Self {{\n    self\n      .{field}\n      .extend({field}.into_iter().map(|value| {splice}));\n    self\n  }}\n",
            field = parameter.name,
            items = parameter.items(),
            splice = parameter.splice("value"),
          ),
        )),
        RustPart::Literal(_) | RustPart::Required(_) => None,
      })
      .collect()
  }

  fn word(text: &str) -> String {
    format!("    words.push({}.into());\n", quote(text, '"'))
  }
}
