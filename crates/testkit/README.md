# testkit

Holds what the tests of several crates share: today an empty folder for each test.

## Inputs & outputs

- In: a base folder and a name; tests pass `env!("CARGO_TARGET_TMPDIR")` as the base.
- Out: the path of the empty folder `<base>/<name>`.

## Core functionality

- Creates the folder with its parents.
- Removes what an earlier run left in it.
- Creates it again, empty, and returns its path.
- Leaves the folder in place after the test, so a failed test can be inspected; `cargo clean` removes it.

## Notes

- For tests alone: `cargo xtask shape` refuses it outside `[dev-dependencies]`.
- Not shipped, so it may touch the disk.
