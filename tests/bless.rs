use super::*;

#[track_caller]
pub(crate) fn assert_file(path: &str, actual: &str) {
  if env::var_os("LANGUE_BLESS").is_some() {
    fs::write(path, actual).unwrap();
    return;
  }

  let Ok(expected) = fs::read_to_string(path) else {
    panic!("`{path}` is missing, run `just bless`");
  };

  assert_eq!(actual, expected, "`{path}` is stale, run `just bless`");
}
