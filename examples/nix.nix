# A small package set

let
  version = "2.12";
  double = x: x * 2;
  greeting = name: "Hello, ${name}!";
  meta = {
    description = "A # in a string is not a comment";
    homepage = "https://example.org/${version}";
  };
  mkPackage = args @ { name, system ? "x86_64-linux", ... }:
    rec {
      inherit name system;
      id = "${name}-${version}";
      script = ''
        echo "${greeting name}" /* not a comment either */
        echo ''${HOME}
      '';
    };
in
rec {
  hello = mkPackage { name = "hello"; };
  summary = meta.description + " for ${meta.homepage}";
  sizes = map double [ 1 2 3 ];
  nested = "outer ${"inner ${toString (double 21)}"}";
  enabled = !(hello ? debug) && version != "";
  inherit version;
}
