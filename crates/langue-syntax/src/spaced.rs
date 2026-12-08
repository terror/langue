fn space(previous: &str, next: &str) -> bool {
  if matches!(previous, "(" | "[" | ".") {
    return false;
  }

  if matches!(next, ")" | "]" | "," | ";" | "." | ":") {
    return false;
  }

  !(matches!(next, "(" | "[") && previous.starts_with('$'))
}

#[must_use]
pub fn spaced(words: &[impl AsRef<str>]) -> String {
  let mut text = String::new();

  for (index, word) in words.iter().enumerate() {
    let word = word.as_ref();

    if index > 0 && space(words[index - 1].as_ref(), word) {
      text.push(' ');
    }

    text.push_str(word);
  }

  text
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spacing() {
    #[track_caller]
    fn case(words: &[&str], expected: &str) {
      assert_eq!(spaced(words), expected);
    }

    case(&["$foo", "(", "$bar", ")"], "$foo($bar)");
    case(&["foo", "(", "$bar", ")"], "foo ($bar)");
    case(&["$foo", ",", "$bar", ";"], "$foo, $bar;");
    case(&["$foo", ".", "$bar"], "$foo.$bar");
    case(&["$foo", "..", "$bar"], "$foo .. $bar");
    case(&["{", "$foo", "}"], "{ $foo }");
  }
}
