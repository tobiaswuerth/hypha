# testkit

Holds what the tests of several crates share: today an empty folder for each test.

## Inputs & outputs

- In: a name. `fresh!("<name>")` passes the test's `CARGO_TARGET_TMPDIR` and the name of its crate along with it.
- Out: the path of the empty folder `<OS temp>/hypha-tests/<checkout>/<crate>/<name>`, where `<checkout>` is a hash of
  the checkout's target folder.

## Core functionality

- Creates the folder with its parents.
- Removes what an earlier run left in it.
- Creates it again, empty, and returns its path. On Unix the path is the one the system resolves it to, which is
  how a command started in the folder names it: on macOS the temporary folder lies behind a link.
- Leaves the folder in place after the test, so a failed test can be inspected.

## Notes

- The folders lie outside the repository, so a store that Hypha keeps for its own development in the checkout never
  answers a test that expects no project.
- Each checkout and each crate gets a folder of its own, so a name needs to be unique only within its crate, and two
  checkouts can run their tests at the same time.
- For tests alone: `cargo xtask shape` refuses it outside `[dev-dependencies]`.
- Not shipped, so it may touch the disk and read the environment.
