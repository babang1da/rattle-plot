# Contributing

Small, focused pull requests are welcome. Charts are for agents, so every change should keep three things true: the binary stays
small and dependency-free, `plot spec` stays short, and each problem a spec can have gets one `warning: ...; fix: ...` line.

## Build and test

```sh
scripts/fetch-toolchain.sh          # once: about 1.3 GB, verifies two independent builds of the Rattle compiler
PLOT_UNPROVED=1 scripts/build.sh    # bin/plot in a few minutes (drop the variable to also run the proof check)
tests/run.sh                        # must print "failed 0"
```

See [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) for why the compiler is an unofficial prebuilt one.

## Guidelines

- Add a case to `tests/run.sh` for every new message or option, and an example in `examples/` for every new chart feature.
- New warnings say what is wrong and how to fix it, with line and column when the spec is to blame.
- Update `src/langspec.rs` (what `plot spec` prints) and the README when the language changes.
- Source is Rattle's Rust dialect in `src/`; no dependencies beyond the standard library.
- English only for code, messages and docs.

Bugs and feature requests: use the issue templates.
