use super::*;

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub(crate) enum OutputFormat {
  #[default]
  Human,
  Json,
}
