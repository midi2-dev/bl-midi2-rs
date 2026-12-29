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

## 🌍 A Tour of midi2 🌍 

todo
