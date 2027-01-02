
# TOI

**Trening Olimpiad Informatycznych**

An open-source platform for training algorithmic problem-solving skills and preparing for informatics olympiads.

## Overview

TOI aims to provide an environment for practicing competitive programming, solving algorithmic problems, and testing solutions automatically.

## Anticheat

The anticheat lives in `src/anticheat/`, a git submodule ([toi-anticheat-base](https://github.com/toi-pl/toi-anticheat-base)).
TOI compiles it in only if `src/anticheat/mod.rs` exists. There is no setting for it.

To clone with the anticheat:

```bash
git clone --recursive git@github.com:toi-pl/toi-monorepo.git
# or, in an existing clone:
git submodule update --init
```

To disable it, just don't check out the submodule (a plain `git clone` without `--recursive`), or remove it from an existing clone:

```bash
git submodule deinit -f src/anticheat
```

Then rebuild. On startup TOI logs `anticheat: disabled`, and `/api/ac/*` no longer exists.
To turn it back on, run `git submodule update --init` and rebuild.

To use a different anticheat (e.g. your own private one), put it in `src/anticheat/` instead:

```bash
git submodule deinit -f src/anticheat
rm -rf src/anticheat
git clone git@github.com:you/your-anticheat.git src/anticheat
```

It has to provide the same entry points as the base (see its [README](https://github.com/toi-pl/toi-anticheat-base)):
`Anticheat::open`, `Anticheat::router` and `Anticheat::judge`. Don't commit this swap to the public repo.


## License

This project is licensed under the GNU General Public License v3.0.
See [LICENSE](LICENSE) for details.

## Contributing

Contributions are welcome! Whether you want to fix bugs, or improve the platform, please check out [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on how to get started, commit conventions, and submitting pull requests.
The people behind TOI are listed in [CONTRIBUTORS.md](CONTRIBUTORS.md).

## AI Transparency Note

Parts of this project are built with AI assistance. We use AI as a productivity tool to ship features faster and iterate on ideas - not as a replacement for engineering fundamentals.

---

<p align="center">
  Made with Rust 🦀
</p>
