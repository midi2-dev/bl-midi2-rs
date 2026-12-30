# Contributing

Contributions are more than welcome!
The library is still in its early development phase. 
There is not even a definite road map at this point.
Please utilise the Issues feature on GitHub 
or open a PR from your own fork to start a discussion ☺️..

## 🛠️ Setting up 🛠️

Please use the provided nix flake for development:

```shell
> nix develop
```

It installs and configures:

* Rust toolchain
* [pre-commit](https://pre-commit.com)
* [release-plz](https://release-plz.dev) and [git-cliff](https://git-cliff.org),
  to preview releases and the changelog

If you use [direnv](https://direnv.net/),
the `.envrc` enters that shell for you whenever you `cd` into the repo.
Approve it once:

```shell
> direnv allow
```

You may add any personal settings in `.envrc.local`, which is ignored from version control.

## 🪝 Hooks 🪝

The repo uses [pre-commit](https://pre-commit.com) to run checks on every commit.
The Nix dev shell installs the hooks when you enter it, if they are missing.
The first commit afterwards takes a minute while pre-commit builds the hook environments.

Commit messages must follow [Conventional Commits](https://www.conventionalcommits.org).

To run every hook over the whole repo:

```shell
> pre-commit run --all-files
```

## 🌳 Branching 🌳

The project uses trunk-based development.
`main` is the trunk and the only long-lived branch.

* Branch off `main`, keep the branch short-lived,
  and open a PR back into `main`.
* CI runs on every PR and every push to `main`.
* `main` should always be releasable:
  nothing is held back on a separate development branch.

## 🚀 Releases and versions 🚀

Each published crate (`midi2` and `midi2-spec`) has its own version,
and [release-plz](https://release-plz.dev) picks the next one.
`midi2-codegen` isn't published.
On every push to `main`, the [release workflow](.github/workflows/release.yml)
rebuilds the `release` branch from `main`, as one commit holding:

* the next version of each crate that changed;
* the new section of `CHANGELOG.md`;
* the version in the README's installation snippet.

The workflow also runs CI on the branch.
When nothing is waiting to be released, it deletes the branch,
so a `release` branch on GitHub means a release is waiting.

**Merging `release` into `main` is how a release is made, and the only thing that publishes.**
GitHub Actions can't open pull requests in this organization,
so a maintainer opens the PR from `release` into `main` by hand.
The PR stays up to date as `main` moves on.
When it is merged, the workflow publishes the new versions to crates.io and tags them:

* `midi2` gets a tag `<version>` (for example `0.12.0`, as before)
  and a GitHub release, whose notes are that version's changelog;
* `midi2-spec` gets a tag `midi2-spec-v<version>`.

Don't push to the `release` branch:
the workflow overwrites it on the next push to `main`.
To choose a bigger bump than the workflow did, mark a commit as breaking (see below).
`midi2`'s version is the project's version.
The settings are in [release-plz.toml](release-plz.toml).

To preview a release locally, without publishing anything:

```shell
> release-plz update
```

It writes the version bumps it would make into the working tree;
discard them afterwards with `git restore .`.

### The changelog

[git-cliff](https://git-cliff.org) writes `CHANGELOG.md`, configured in [cliff.toml](cliff.toml).
It follows `midi2`'s releases.
A commit's description becomes its changelog entry, grouped by its type,
so write it for a midi2 user.
`chore` and `ci` commits are left out.

To preview the changelog of the changes not yet released:

```shell
> git cliff --unreleased
```

Set `GITHUB_TOKEN` to have it list new contributors.

### How commits decide the bumps

release-plz works out each crate's bump from two things, and uses the larger:

* **The commits that touched that crate's files.**
  A breaking commit (`feat!:`, or a `BREAKING CHANGE:` footer) is a breaking bump,
  which below 1.0 means the minor version goes up.
  Any other commit is a patch bump.
  The scope in `feat(sysex)` is for people reading the history:
  release-plz goes by the files a commit changed, not by its scope.
* **[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks).**
  It compares `midi2`'s public API with the last published version.
  If the API broke, the bump becomes breaking even when no commit said so.

Commit with that in mind:

* **Mark with `!` what cargo-semver-checks can't see,** such as a change of behaviour.
  It does catch an API break that you forgot to mark.
* **Keep a breaking change in a commit of its own,** touching only the crate it breaks.
  The `!` applies to every crate the commit touches.

## 🧱 Building 🧱

To build, simply follow the usual cargo flow.

```shell
> cargo build --all --all-features
```

## Tests

The project currently has a unit test, and documentation test coverage,
but no integration test coverage yet.
To run all the tests, follow the usual cargo flow.

When adding new features please try to cover the new code
with appropriate unit test cases.

```shell
> cargo test --all --all-features
```

## 🧬 Regenerating messages 🧬

Every message type is generated from the description of the MIDI 2.0 UMP format in
[`crates/spec/ksy`](crates/spec/ksy), written in [Kaitai Struct](https://kaitai.io).
The generated code is checked in, in a `generated.rs` in each message group's module.
Don't edit those files: change the description, or the generator in
[`midi2-codegen`](crates/codegen), and regenerate:

```shell
> cargo codegen
```

CI fails if a generated file is out of date; `cargo codegen --check` runs the same check.

Rust-specific choices the description leaves out live in
[`crates/codegen/src/bindings.rs`](crates/codegen/src/bindings.rs):
the hand-written types and codecs a field uses (text, sysex payloads, controllers, …),
cargo features, and the traits each group's enum implements.
[`midi2-spec`'s README](crates/spec/README.md) documents the description's conventions.

## 🌍 A Tour of midi2 🌍 

todo
