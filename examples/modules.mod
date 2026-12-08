# A module's definitions are reached with `.`

module geometry {
  let unit = 1;

  fn square(x) = x * x;

  module circle {
    fn area(r) = 3 * square(r);
  }
}

let side = geometry.square(geometry.unit + 1);
let total = geometry.circle.area(side) + side;
