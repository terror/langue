use super::*;

fn bless() -> bool {
  env::var_os("LANGUE_BLESS").is_some()
}

#[track_caller]
pub(crate) fn assert_absent(path: &str) {
  let path = Path::new(path);

  if bless() {
    fs::remove_dir_all(path).ok();
    fs::remove_file(path).ok();
    return;
  }

  assert!(
    !path.exists(),
    "`{}` is stale, run `just bless`",
    path.display(),
  );
}

#[track_caller]
pub(crate) fn assert_directory(directory: &str, artifacts: &[Artifact]) {
  if bless() {
    fs::remove_dir_all(directory).ok();
  }

  for artifact in artifacts {
    assert_file(
      &format!("{directory}/{}", artifact.path.display()),
      &artifact.contents,
    );
  }

  let mut paths = artifacts
    .iter()
    .map(|artifact| artifact.path.display().to_string())
    .collect::<Vec<String>>();

  paths.sort();

  let root = Path::new(directory);

  assert_eq!(
    files(root, root),
    paths,
    "`{directory}` has stale files, run `just bless`",
  );
}

#[track_caller]
pub(crate) fn assert_file(path: &str, actual: &str) {
  if bless() {
    fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    fs::write(path, actual).unwrap();
    return;
  }

  let Ok(expected) = fs::read_to_string(path) else {
    panic!("`{path}` is missing, run `just bless`");
  };

  assert_eq!(actual, expected, "`{path}` is stale, run `just bless`");
}
