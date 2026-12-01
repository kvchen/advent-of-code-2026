{ pkgs, lib, config, inputs, ... }:

{
  # https://devenv.sh/packages/
  packages = [
    pkgs.git
    pkgs.cargo-watch
    pkgs.cargo-nextest
    pkgs.hyperfine
  ];

  # https://devenv.sh/languages/rust/
  languages.rust = {
    enable = true;
    channel = "stable";
    components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" ];
  };

  # https://devenv.sh/basics/
  enterShell = ''
    rustc --version
    cargo --version
  '';

  # https://devenv.sh/tests/
  enterTest = ''
    cargo test
  '';

  # See full reference at https://devenv.sh/reference/options/
}
