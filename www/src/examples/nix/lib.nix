# Top-level attributes are visible to files that import this one

rec {
  double = x: x * 2;
  quadruple = x: double (double x);
  greet = name: "Hello, ${name}!";
}
