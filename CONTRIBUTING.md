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

- Rust toolchain
- [pre-commit](https://pre-commit.com)
- [just](https://just.systems), to run the development commands below
- [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz), to run the fuzz targets
- [release-plz](https://release-plz.dev) and [git-cliff](https://git-cliff.org),
  to preview releases and the changelog
- the [Kaitai Struct](https://kaitai.io) compiler and its Python runtime, to check the message description
- [cargo-hack](https://github.com/taiki-e/cargo-hack) and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny),
  for the checks CI runs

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

The markdown is formatted with [prettier](https://prettier.io)
and linted with [markdownlint](https://github.com/DavidAnson/markdownlint),
and CI checks both.
Lines break where the sentence or clause does, not at a fixed width,
and prettier aligns the columns of tables so they read unrendered.
The rules are in [.markdownlint-cli2.yaml](.markdownlint-cli2.yaml).
To format and lint the markdown alone:

```shell
> pre-commit run prettier --all-files
> pre-commit run markdownlint-cli2 --all-files
```

## 🌳 Branching 🌳

The project uses trunk-based development.
`main` is the trunk and the only long-lived branch.

- Branch off `main`, keep the branch short-lived,
  and open a PR back into `main`.
- CI runs on every PR and every push to `main`.
- `main` should always be releasable:
  nothing is held back on a separate development branch.

## 🚀 Releases and versions 🚀

Each published crate (`midi2` and `midi2-spec`) has its own version,
and [release-plz](https://release-plz.dev) picks the next one.
`midi2-codegen` isn't published.
On every push to `main`, the [release workflow](.github/workflows/release.yml)
rebuilds the `release` branch from `main`, as one commit holding:

- the next version of each crate that changed;
- the new section of `CHANGELOG.md`;
- the version in the README's installation snippet.

The workflow also runs CI on the branch.
When nothing is waiting to be released, it deletes the branch,
so a `release` branch on GitHub means a release is waiting.

**Merging `release` into `main` is how a release is made, and the only thing that publishes.**
GitHub Actions can't open pull requests in this organization,
so a maintainer opens the PR from `release` into `main` by hand.
The PR stays up to date as `main` moves on.
When it is merged, the workflow publishes the new versions to crates.io and tags them:

- `midi2` gets a tag `<version>` (for example `0.12.0`, as before)
  and a GitHub release, whose notes are that version's changelog;
- `midi2-spec` gets a tag `midi2-spec-v<version>`.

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

- **The commits that touched that crate's files.**
  A breaking commit (`feat!:`, or a `BREAKING CHANGE:` footer) is a breaking bump,
  which below 1.0 means the minor version goes up.
  Any other commit is a patch bump.
  The scope in `feat(sysex)` is for people reading the history:
  release-plz goes by the files a commit changed, not by its scope.
- **[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks).**
  It compares `midi2`'s public API with the last published version.
  If the API broke, the bump becomes breaking even when no commit said so.

Commit with that in mind:

- **Mark with `!` what cargo-semver-checks can't see,** such as a change of behaviour.
  It does catch an API break that you forgot to mark.
- **Keep a breaking change in a commit of its own,** touching only the crate it breaks.
  The `!` applies to every crate the commit touches.

## Commands

The [justfile](justfile) holds the project's development commands.
Run `just` on its own to list them.

| Command         | What it does                                                                 |
| --------------- | ---------------------------------------------------------------------------- |
| `just build`    | Builds the whole project. Arguments go to `cargo build`.                     |
| `just test`     | Tests the whole project with every feature, then none. Arguments go to both. |
| `just generate` | Regenerates the message code (see below). `--check` only checks it.          |
| `just fuzz`     | Runs each sysex fuzz target for 60 seconds; `just fuzz 600`, for 10 minutes. |
| `just check`    | Runs every check CI runs.                                                    |

"The whole project" is every crate in the workspace but the fuzz targets,
which only cargo-fuzz can build.
Plain `cargo build` and `cargo test` cover the same crates.

Each CI job runs one of the recipes `just check` runs, such as `just clippy`,
in the same dev shell, so `just check` runs locally what CI runs.

## 🧱 Building 🧱

```shell
> just build --all-features
```

## 🧪 Tests 🧪

The project has unit and documentation tests, but no integration tests yet.
When adding new features please try to cover the new code
with appropriate unit test cases.

```shell
> just test
```

### Fuzzing

The [fuzz targets](fuzz/fuzz_targets) feed random payloads through
the sysex7 and sysex8 messages and check that they come back unchanged.

```shell
> just fuzz
```

They run without a sanitizer, so the stable toolchain can build them.
A failing input is saved in `fuzz/artifacts`; replay it with
`cargo fuzz run --sanitizer none <target> fuzz/artifacts/<target>/<file>`.

## 🧬 Regenerating messages 🧬

Every message type is generated from the description of the MIDI 2.0 UMP format in
[`crates/spec/ksy`](crates/spec/ksy), written in [Kaitai Struct](https://kaitai.io).
The generated code is checked in, in a `generated.rs` in each message group's module.
Don't edit those files: change the description, or the generator in
[`midi2-codegen`](crates/codegen), and regenerate:

```shell
> just generate
```

CI fails if a generated file is out of date; `just generate --check` runs the same check.

Rust-specific choices the description leaves out live in
[`crates/codegen/src/bindings.rs`](crates/codegen/src/bindings.rs):
the hand-written types and codecs a field uses (text, sysex payloads, controllers, …),
cargo features, and the traits each group's enum implements.
[`midi2-spec`'s README](crates/spec/README.md) documents the description's conventions.

## 🌍 A Tour of midi2 🌍

This section follows one message, MIDI 2.0 Note On,
from its description in the spec to the Rust you call.

### The workspace

| Crate             | What it holds                                                            |
| ----------------- | ------------------------------------------------------------------------ |
| [`midi2`]         | The library: buffers, traits, message types and their codecs.            |
| [`midi2-spec`]    | Every UMP message described in Kaitai Struct, and a loader into a model. |
| [`midi2-codegen`] | Reads that model and writes the Rust for each message.                   |

[`midi2`]: crates/midi2
[`midi2-spec`]: crates/spec
[`midi2-codegen`]: crates/codegen

`midi2` and `midi2-spec` are published to crates.io; `midi2-codegen` isn't.

`midi2` doesn't depend on the other two:
the code they produce is checked in, so building `midi2` runs no generator.

### 1. The description

Each message group has a `.ksy` file in [`crates/spec/ksy`](crates/spec/ksy),
one per UMP message type, and [`ump.ksy`](crates/spec/ksy/ump.ksy) ties them together.
A message is a Kaitai type whose `seq` lists every field from the most significant bit of word 0,
reserved bits included, so it reads like the figure in the spec:

```yaml
note_on:
  doc: MIDI 2.0 Note On.
  doc-ref: M2-104-UM §7.4.2
  -midi2-size: { ump-words: 2 }
  seq:
    - { id: message_type, type: b4, valid: 0x4 }
    - { id: group, type: b4 }
    - { id: status, type: b4, valid: 0b1001 }
    - { id: channel, type: b4 }
    - { id: reserved_0, type: b1 }
    - { id: note_number, type: b7, doc: The note to start. }
    - {
        id: attribute_type,
        type: u1,
        enum: note_attribute_type,
        -midi2-hidden: true,
      }
    - { id: velocity, type: u2, doc: How hard the note was struck. }
    - { id: attribute_data, type: u2, -midi2-hidden: true }
  instances:
    attribute:
      value: attribute_data
      -midi2-union:
        { discriminant: attribute_type, payload: attribute_data, absent: none }
```

- `valid` marks a constant: the message type and the status.
- Keys beginning with `-midi2-` carry what Kaitai has no construct for, such as sizes,
  values built from several fields, and fields that only feed another.
  Kaitai's own compiler ignores them, so the files stay standard `.ksy`,
  and CI compiles them with it.
- A MIDI 1.0 message also has a `…_bytes` type, linked to its UMP type with `-midi2-bytes-of`.
  Fields with the same id in both are one field that lives in both forms.

[`midi2-spec`'s README](crates/spec/README.md) is the reference for these conventions.

### 2. The model

[`midi2_spec::load()`](crates/spec/src/load.rs) parses the files and works out each field's position:
`note_number` above is word 0, bits 14 to 8.
It returns a [`Spec`](crates/spec/src/model.rs) of `Group`s, `Message`s, `Field`s and `Enum`s.
It then checks the description against the rules in [`validate.rs`](crates/spec/src/validate.rs):
fields fill their packet exactly and stay inside one 32-bit word,
constants fit their fields, every message has a dispatch case, references resolve, and so on.
[`tests/profile.rs`](crates/spec/tests/profile.rs) breaks each rule once to show that its check fires.

Nothing in the model is Rust-specific.

### 3. The generator

`just generate` runs [`midi2-codegen`](crates/codegen/src/main.rs),
which writes one `generated.rs` into each group's module
and [`message/generated.rs`](crates/midi2/src/message/generated.rs) for `UmpMessage` and `BytesMessage`.

- [`layout.rs`](crates/codegen/src/layout.rs) turns each field into a property type.
- [`message.rs`](crates/codegen/src/message.rs) emits a message's struct, accessors, constructors and trait impls.
- [`aggregate.rs`](crates/codegen/src/aggregate.rs) emits each group's enum and its dispatch.
- [`enums.rs`](crates/codegen/src/enums.rs) emits enums such as `Tonic`.
- [`bindings.rs`](crates/codegen/src/bindings.rs) holds every choice the description leaves to Rust:
  which fields use hand-written codecs, cargo features, and the traits each group's enum implements.
  When the generator needs Rust-only knowledge, it goes here, never in the `.ksy` files.

### 4. The generated code

For Note On, the generator writes:

```rust
/// MIDI 2.0 Note On.
///
/// Specified in M2-104-UM §7.4.2.
#[derive(PartialEq, Eq, Clone, Copy)]
pub struct NoteOn<B: crate::buffer::Ump>(pub(crate) B);

impl<B: crate::buffer::Ump> NoteOn<B> {
    pub fn note_number(&self) -> crate::ux::u7 {
        crate::detail::property::read::<UmpBits<crate::ux::u7, 0, 14, 8>, B>(&self.0)
    }
    pub fn set_note_number(&mut self, value: crate::ux::u7)
    where
        B: crate::buffer::BufferMut,
    {
        crate::detail::property::write::<UmpBits<crate::ux::u7, 0, 14, 8>, B>(&mut self.0, value);
    }
    // …
}
```

and with it `try_from` (which validates every property),
the `new` family of constructors, `Data`, `Size`, `Grouped`, `Channeled`, `Debug`,
the `Rebuffer*` conversions, and `From<NoteOn<B>>` for `ChannelVoice2<B>` and `UmpMessage<B>`.
`ChannelVoice2::try_from` reads the status nibble and dispatches to the matching message.

### 5. The runtime underneath

A message is a thin wrapper around a buffer `B`.
Every accessor reads or writes the buffer directly: nothing is decoded ahead of time.

- **Buffers** ([`buffer.rs`](crates/midi2/src/buffer.rs)):
  `Buffer` is anything that can lend a slice of `u32` (`Ump`) or `u8` (`Bytes`).
  `BufferMut` unlocks setters, `BufferDefault` unlocks `new()`,
  and `BufferResize` or `BufferTryResize` let a message grow.
  So the same `NoteOn` works over `&[u32]`, `[u32; 4]` or `Vec<u32>`.
- **Properties** ([`detail/property.rs`](crates/midi2/src/detail/property.rs)):
  `ReadProperty`, `WriteProperty` and `ResizeProperty` say how a value is read, validated and written.
- **Field types** ([`detail/fields.rs`](crates/midi2/src/detail/fields.rs)):
  generic properties whose layout is in const parameters.
  `UmpBits<T, WORD, MSB, LSB>` is a field of the UMP form;
  `HybridBits<…>` also has a position in the MIDI 1.0 byte form;
  `Constant`, `UmpEnum`, `UmpU14`, `UmpOptional…`, `UmpUnion` and the rest cover the other shapes.
  The value types implement `FieldValue` or `FieldEnum`.
- **Hand-written codecs** stay next to their group:
  Note On's attribute (`channel_voice2/attribute.rs`), the per-note controller (`controller.rs`),
  key signature sharps and flats (`flex_data/set_key_signature.rs`),
  the text of flex data and UMP stream messages, and the sysex payloads.
  `bindings.rs` points the generator at them.

Each message keeps a file of its own, such as
[`channel_voice2/note_on.rs`](crates/midi2/src/channel_voice2/note_on.rs),
which now holds only its tests.

### Changing or adding a message

1. Edit the group's `.ksy` file. Check fields against the spec's figures, and give each message a `doc-ref`.
2. If the message needs something Rust-specific, such as a hand-written codec, add it to `bindings.rs`.
3. Run `just generate`, then `just test`.
4. Add tests next to the message, in its own file, as the existing ones do.
