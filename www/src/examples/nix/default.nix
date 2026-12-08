# Attributes of lib.nix resolve through the import

let
  lib = import ./lib.nix;
in
with lib;
{
  doubled = map double [ 1 2 3 ];
  greeting = greet "world";
}
