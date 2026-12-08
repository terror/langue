# Top-level functions and modules are visible to files that import this one

fn square(x) = x * x;

module circle {
  fn area(r) = 3 * square(r);
}
