# Contributing to TOI

We welcome contributions of all kinds - whether it's writing code, reporting bugs or tests.

## Getting the code

```bash
git clone --recursive git@github.com:toi-pl/toi-monorepo.git
```

`--recursive` also checks out the anticheat (`src/anticheat/`, a submodule). You can leave it out:
TOI then builds without an anticheat. See the Anticheat section in [README.md](README.md).

You need Rust 1.97 or newer (some dependencies of `sandbox/` require it).

## Before you push

CI runs these, so run them first:

```bash
cargo fmt
cargo clippy --all-targets
cargo test
```

`cargo fmt` skips `src/anticheat/`. If you changed it, format it separately:

```bash
rustfmt --edition 2024 --config-path rustfmt.toml src/anticheat/*.rs
```

CI only runs for the parts of the repo you changed: the `CI` workflow for the Rust code,
the `Anticheat` workflow for the Rust code and the anticheat submodule.

## Pull requests

**Fork & Branch**  
Fork the repository and create a new branch for your feature or fix.

**Submit a PR**  
Open a pull request with a clear description of your changes.
In your pull requests please use the following format: `[part of the project that was mainly changed] brief "title" of the change`
For example: `[docs] improve README.md`
