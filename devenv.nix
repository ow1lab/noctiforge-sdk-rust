{pkgs, ...}: {
  languages.rust = {
    enable = true;
    channel = "nightly";

    components = ["rustc" "cargo" "clippy" "rust-analyzer" "rust-src" "rustfmt"];

    targets = [
      "wasm32-wasip1"
    ];
  };
  packages = with pkgs; [
    cargo-nextest
    protobuf
  ];
  git-hooks.hooks = {
    clippy.enable = true;
  };
}
