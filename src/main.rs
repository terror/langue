use {
  arguments::Arguments,
  clap::{Parser, builder::styling},
};

mod arguments;

fn main() {
  Arguments::parse();
}
