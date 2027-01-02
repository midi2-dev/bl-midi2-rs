{
  description = "midi2 — ergonomic, versatile, strong types wrapping MIDI 2.0 message data";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "aarch64-darwin"
        "x86_64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            # Latest stable toolchain; `nix flake update` moves it forward. NOTE: the
            # minimal profile, which leaves out the offline standard library docs
            # (rust-docs, ~800 MB) that CI would otherwise download with the shell.
            (pkgs.rust-bin.stable.latest.minimal.override {
              extensions = [
                "clippy"
                "rustfmt"
                "rust-src"
                "rust-analyzer"
              ];
            })
            # Runs the git hooks in .pre-commit-config.yaml. NOTE: built without its
            # tests, which need a toolchain for every hook language. The binary cache
            # often lacks pre-commit on aarch64-darwin, and building it as packaged
            # builds .NET from source.
            (pkgs.pre-commit.overridePythonAttrs {
              doCheck = false;
              # NOTE: pytest runs in a phase of its own, which doCheck doesn't skip.
              dontUsePytestCheck = true;
              # NOTE: only points the tests at .NET.
              env = { };
            })
            # Preview releases and the changelog locally; CONTRIBUTING.md says how.
            pkgs.release-plz
            pkgs.git-cliff
            # Compiles midi2-spec's Kaitai Struct files, to check they are standard .ksy.
            pkgs.kaitai-struct-compiler
            # Decodes the test vectors with the Python parser Kaitai generates.
            (pkgs.python3.withPackages (ps: [ ps.kaitaistruct ]))
            # Checks that each feature builds on its own.
            pkgs.cargo-hack
            # Checks the dependencies' licenses and advisories against deny.toml.
            pkgs.cargo-deny
            # Runs the development commands in the justfile.
            pkgs.just
            # Runs the fuzz targets in fuzz/ (`just fuzz`).
            pkgs.cargo-fuzz
          ];

          shellHook = ''
            # NOTE: CI loads this shell to run its checks, and commits nothing.
            if [ -z "''${CI:-}" ]; then
              # Use the repo's commit message template. NOTE: only when none is set
              # for this clone, so a personal template set with `git config --local` wins.
              git config --local --get commit.template >/dev/null \
                || git config --local commit.template COMMIT_MESSAGE_TEMPLATE

              # Install the git hooks if they are missing, so a clone is checked from its
              # first commit. NOTE: the hook environments are built on first use, not here,
              # to keep entering the shell fast.
              for hook in pre-commit commit-msg; do
                [ -f "$(git rev-parse --git-path hooks/$hook)" ] \
                  || pre-commit install --hook-type "$hook" >/dev/null
              done
            fi

            # Greet a person entering the shell with the logo. NOTE: only for a person:
            # `nix develop` gives them an interactive shell, and direnv (.envrc) loads
            # the shell from a non-interactive one with its stderr on their terminal.
            # A script (`nix develop -c`, direnv with stderr off a terminal, as in an
            # editor's direnv extension or CI) gets neither, and no logo. It goes to
            # stderr because direnv keeps stdout.
            if [[ $- == *i* ]] || { [ -n "''${DIRENV_IN_ENVRC:-}" ] && [ -t 2 ]; }; then
              cat >&2 <<'EOF'

             _  _  __  ____  __  ____
            ( \/ )(  )(    \(  )(___ \
            / \/ \ )(  ) D ( )(  / __/
            \_)(_/(__)(____/(__)(____)

            EOF
            fi
          '';
        };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
