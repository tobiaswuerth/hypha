# xtask

Runs the gate: every check a change must pass, in one command, stopping at the first that fails.

## Inputs & outputs

- In: a command (`gate`, `fmt`, `lint`, `shape`, `test`, `setup`); the workspace's manifests and `.rs` files.
- Out: one line for each session, the findings of `shape` as `path:line: problem`, and the fix for the session that
  failed; exit code 0 or 1.

## Core functionality

- `fmt` runs `cargo fmt --all --check`.
- `lint` runs `cargo clippy --workspace --all-targets --locked` against the lint table of `Cargo.toml`.
- `shape` holds each manifest to its row in `[workspace.metadata.layers]` and to what the workspace sets once:
  version, edition, lints and the versions of dependencies.
- `shape` holds the code: no comments, no `#[allow]` or `#[expect]`, no file over 400 lines, no tests and no `static`
  in `src/`, one meaning for each type name.
- `shape` keeps each effect in its home crate: environment, process, clock and streams in `hypha`, the disk in
  `store`, network and threads nowhere.
- `test` runs every test under `cargo llvm-cov` and fails unless tests run every line.
- `setup` installs the pinned `cargo-llvm-cov`.

## Notes

- `shape` reads text, not syntax: it sees `std::<module>` paths, grouped or not, and a list of calls on paths such as
  `.exists()`.
- `xtask` and `testkit` are not shipped and may use every effect.
