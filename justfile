# Development commands. Run `just` to list them; CONTRIBUTING.md explains each.

# NOTE: pass recipe arguments to commands as "$@", so arguments with spaces survive.
set positional-arguments

# List the recipes.
default:
    @just --list

# Build the whole project (every crate but the fuzz targets). Arguments go to `cargo build`.
build *args:
    cargo build "$@"

# Test the whole project (every crate but the fuzz targets). Arguments go to `cargo test`.
test *args:
    cargo test "$@"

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
