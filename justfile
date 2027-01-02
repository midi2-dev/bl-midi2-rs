# Development commands. Run `just` to list them; CONTRIBUTING.md explains each.

# NOTE: pass recipe arguments to commands as "$@", so arguments with spaces survive.
set positional-arguments

# List the recipes.
default:
    @just --list

# Build the whole project (every crate but the fuzz targets). Arguments go to `cargo build`.
build *args:
    cargo build "$@"

# Test the whole project (every crate but the fuzz targets) with every feature, then with none. Arguments go to both `cargo test` runs.
test *args:
    cargo test --all-targets --all-features "$@"
    cargo test --all-targets --no-default-features "$@"

# Run every check CI runs. Each recipe here is one CI job.
check: test hack check-codegen check-kaitai deny clippy check-markdown

# NOTE: --workspace checks each package on its own, so features enabled by the examples
# can't hide a feature that doesn't build alone. The fuzz targets are left out, as in `test`.
# Check that each feature builds on its own.
hack:
    cargo hack check --workspace --exclude midi2-fuzz --each-feature --no-dev-deps

# Check that the generated message code is up to date.
check-codegen: (generate "--check")

# Check that crates/spec/ksy is standard Kaitai Struct: compile it, and decode test vectors with the parser.
check-kaitai:
    #!/usr/bin/env bash
    set -euo pipefail
    out=$(mktemp -d)
    trap 'rm -rf "$out"' EXIT
    kaitai-struct-compiler -t python --outdir "$out" crates/spec/ksy/ump.ksy
    python crates/spec/tests/kaitai/decode.py "$out"

# Check midi2's dependencies' licenses and advisories against deny.toml.
deny:
    cargo deny --manifest-path crates/midi2/Cargo.toml check all

# Lint with Clippy, failing on any warning.
clippy:
    cargo clippy --all-features -- -D warnings

# Check the markdown's formatting and lint it, with the git hooks' versions and settings.
check-markdown:
    #!/usr/bin/env bash
    set -uo pipefail
    # NOTE: lint even when the formatting check fails, to report both.
    status=0
    pre-commit run prettier --all-files --show-diff-on-failure || status=1
    pre-commit run markdownlint-cli2 --all-files || status=1
    exit "$status"

# Regenerate midi2's message code from crates/spec/ksy. `just generate --check` only checks it's up to date.
generate *args:
    cargo run --quiet --package midi2-codegen -- "$@"

# Fuzz the sysex payload code: each target for `seconds`. Further arguments go to libFuzzer.
fuzz seconds="60" *args:
    #!/usr/bin/env bash
    set -euo pipefail
    shift
    # NOTE: no sanitizer, so the stable toolchain can build the targets.
    # AddressSanitizer needs nightly, and midi2 has no unsafe code for it to check;
    # libFuzzer still catches panics and failed assertions.
    for target in $(cargo fuzz list); do
        cargo fuzz run --sanitizer none "$target" -- -max_total_time={{ seconds }} "$@"
    done
