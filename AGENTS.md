# Working on Hypha

A change is done when `cargo xtask gate` ends with `xtask: passed`. Quote that line in your report.

[README.md](README.md) says what Hypha is to become. Before you change a crate, read its `README.md`.

## Where code goes

Decide in `domain`, act at the edge.

- `domain` decides from values: pure functions and immutable values.
- `store` observes and writes the disk. It decides nothing.
- `app` runs a use case: observe with `store`, decide with `domain`, answer.
- `cli` and `mcp` translate between the outside and `app`.
- `hypha`, the binary, reads the arguments and the environment and writes the streams.

A function that needs the time, a random value or a setting takes it as a parameter. The binary reads it once and
passes it down in `Setting`.

## A change, step by step

1. Write a test of the behaviour in the crate's `tests/`, through public functions. Done when it fails for the
   reason you expect.
2. Change the code. Done when that test passes.
3. Run `cargo xtask gate`. Done when it ends with `xtask: passed`.
4. A change a user can see gets a line under "Unreleased" in `CHANGELOG.md`. A change of what a crate does gets its
   `README.md` updated.

## A new verb

1. `app`: write the use case and its `Verb`, and add the verb to `VERBS`. The command line has it from then on.
2. `mcp`: if agents get it, add a `#[tool]` function that runs the verb.
3. `README.md`: add its row to the table of commands.

Tests hold all three to `VERBS`.

## When a check fails

Each finding says what to change: change the code. The lint table and `[workspace.metadata.layers]` in `Cargo.toml`,
and the rules in `xtask`, change only with the maintainer's approval. When you think a check is wrong, stop and ask.

What the checks do not say for themselves:

- Names, types and tests carry the meaning. The code holds no comments.
- A message to a user or an agent names the fix: `no project in <folder> or above it: run hypha init ...`.
- Tests return `Result` and use `?`, since `unwrap`, `expect` and `panic!` are denied in tests too.
- A test that needs a folder takes it from `hypha_testkit::fresh(env!("CARGO_TARGET_TMPDIR"), "<name>")`.
- The gate counts lines. A closure or a `?` on a line of its own is a line: write the test that takes that path.

## Setup

`cargo xtask setup`, once. It needs rustup, a C compiler and the network.
