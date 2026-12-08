use super::*;

pub(crate) struct MarkerComment<'a> {
  pub(crate) line: usize,
  pub(crate) marker: Result<Marker<'a>, String>,
  pub(crate) trailing: bool,
}
