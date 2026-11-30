# Contributing

Start feature and fix branches from `develop` and select **develop** as the
pull request base. [Open a PR against develop](https://github.com/shaloong/ocio-rs/compare/develop...).
`main` is the default and release branch; only this repository's `develop`
branch is promoted to it. See the [release guide](docs/RELEASING.md) for promotion and synchronization.

## Changes

- Follow the upstream OCIO behavior for the selected API level. In the safe
  layer, model ownership, lifetimes and errors; keep application policy with callers.
- Gate version-specific APIs in the bridge, FFI declarations, wrappers and tests.
- For a behavior change, add a native regression test. For backend selection,
  add a case to `ocio-sys/tests/build_configuration.rs`.
- Update the relevant documentation. Keep the English and Chinese READMEs
  and migration notes consistent.
- Use English Conventional Commit subjects. In the PR description, explain
  the change, which backend or interface it affects, and how you verified it.
  Use English for review comments and preserve contributor commits when merging.

## Local checks

Run from the repository root. For formatting, lint and interface tests:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --no-default-features --features stub,v2_6 -- -D warnings
cargo test --workspace --no-default-features --features stub,v2_6
```

For native processing changes, exercise the bundled library:

```sh
cargo test --locked --workspace --features bundled,v2_6 -- --test-threads=1
```

For changes to the binding surface, initialize the `third_party/OpenColorIO`
submodule and run `cargo run --no-default-features --features stub --bin check_parity -- --check-l3`.
For packaging changes, follow the [candidate validation steps](docs/RELEASING.md#candidate-validation).
See the [development guide](docs/DEVELOPMENT.md) for architecture and build overrides.
