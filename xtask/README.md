# xtask

Runs the gate: every check a change must pass, in one command, stopping at the first that fails.

## Inputs & outputs

- In: a command (`gate`, `files`, `fmt`, `shape`, `lint`, `inputs`, `test`, `setup`); the files git lists; the
  workspace's manifests, cargo configuration and `.rs` files; cargo's report of a build and the lists of the files each
  unit of it read; the home folder from `USERPROFILE` or `HOME` and the other
  variables of the environment.
- Out: one line for each session, the findings of `files`, `shape` and `inputs` as `path:line: problem`, and the fix for the
  session that failed; exit code 0 or 1.

## Core functionality

- The gate runs the fast sessions first: `files`, `fmt`, `shape`, `lint`, `inputs`, `test`.
- `files` refuses a file git neither tracks nor ignores: `git add -N` it, or name it in `.gitignore`. It refuses an
  ignored file the build reads: a `.rs` or `.toml` file, `Cargo.lock`, or a folder in `crates/` or `xtask/`. In
  tracked text it refuses a byte order mark, a merge conflict marker, a missing final newline, the home folder of
  the machine running the gate, and UTF-8 that was read in another encoding and saved again: U+00C2 or U+00C3 before
  a character of U+0080 to U+00BF or of Windows-1252's punctuation, or U+00E2 before U+20AC, as a middle dot `·`
  becomes U+00C2 U+00B7. It refuses a tracked file over 512 KiB, `Cargo.lock` aside, and a tracked file it cannot
  read, with the error; one deleted and not yet removed with `git rm` passes, as there is nothing to read.
- `fmt` runs `cargo fmt --all --check`, then Biome's format check over the page and its configuration.
- `shape` holds each manifest to its row in `[workspace.metadata.layers]`, for every platform, and to what the
  workspace sets once: version, edition, lints and the versions of dependencies. No target names its file with
  `path`, no package names a build script, and no member holds `build.rs`, `examples/` or `benches/`.
- `shape` pins the configuration: the lint table equals its copy in `src/pinned.rs`, the release build checks for
  overflow and no profile turns the check off, the `xtask` alias builds with `--locked`, and `.cargo/config.toml`
  links the C runtime into `hypha.exe` with the two lines of `LINKS` in `src/pinned.rs`, the flags directly under
  their header, so that it starts on a Windows without the Visual C++ runtime. It refuses a `clippy.toml` or
  `.clippy.toml` wherever clippy would read one, a cargo configuration beside `.cargo/config.toml` (`.cargo/config`
  among them), and every other `rustflags`, `-A`, `--allow`, `--cap-lints` and `CLIPPY_CONF_DIR` in
  `.cargo/config.toml`. It refuses a set variable of the environment whose name holds `RUSTFLAGS`,
  `CLIPPY_CONF_DIR`, `CARGO_ALIAS_` or `OVERFLOW_CHECKS`, since each can steer the build.
- `shape` holds the code: no comments, `#[doc = ...]` included, no `#[allow]`, `#[expect]` or `#[warn]`, however many
  lines the attribute takes, no file over 400 lines, no tests and no `static` in `src/`, one meaning for each type
  name. Every file under `src/` and under a folder of `tests/` is declared by a `mod` line of its parent; no module
  names its file with `#[path]`, and no file is pasted in with `include!`. In the page, `remarks` reads each script,
  style, markup and declaration as its language does (`scripts` for scripts and JSDoc), past strings, templates,
  patterns, attribute values and raw text, into the expressions of templates and the scripts and styles of markup, and
  names every comment: a JSDoc block may hold only type tags (`TAGS`), each with its type and at most one name.
- `shape` keeps each effect in its home crate: environment, process, clock (`std::time`, any `Instant`), random
  values (`RandomState`) and streams in `hypha`; tokio's timers in `hypha`, `mcp` and `web`, for the heartbeat and
  for slow requests; the disk and `std::os` in `store`; the network (`std::net`, `tokio::net`) in `web`; threads and
  tokio's `fs`, `process` and `signal` nowhere.
- `shape` holds lessons, one row of `LESSONS` each: no clock and no sleep in `tests/`, no `HashMap` or `HashSet` in
  `src/` or `tests/`.
- `lint` runs `cargo clippy --workspace --all-targets --locked` against the lint table of `Cargo.toml`, then over the
  page Biome's lints of `biome.jsonc` with warnings as errors and the TypeScript compiler of `tsconfig.json`.
- `inputs` asks the build what it read rather than guessing it from names: it runs clippy over the workspace with
  cargo's JSON report, reads for each unit of a member the list of files the compiler wrote beside it, and refuses each
  file in the checkout that a unit read and git does not track, an embedded page or template as much as a source. It
  refuses a unit that left no such list, and a file read by a name that git tracks in other case, which a system that
  tells case apart cannot find. `files` still refuses the ignored manifests and `Cargo.lock`, which cargo reads
  itself and no list names. No list names what a build script or a procedural macro reads as it runs; no member has
  one.
- `test` runs every test under `cargo llvm-cov` and fails unless the tests run every line and every function. Then
  `node --test` runs the page's tests and fails unless they run every line, branch and function of
  `crates/web/page/*.js`; then it builds the binary and drives it in a browser with `tests/browser.e2e.js`.
- `setup` installs the pinned `cargo-llvm-cov`, and the page's tools of `package-lock.json` with `npm ci`, running
  none of their install scripts; `npm` is `npm.cmd` on Windows.

## Notes

- `shape` reads text, not syntax: it sees `std::<module>` and `tokio::<module>` paths, grouped or not, a list of
  calls on paths such as `.exists()`, also named as `Path::exists`, a list of names such as `RandomState`, and in
  `src/` any attribute that names the word `test`.
- `files` finds the home folder however a file writes it: with either slash, doubled backslashes, in any case,
  percent-encoded, with its letters composed or decomposed, and as the 8.3 short name Windows gives a long one
  (`C:\Users\ADALOV~1`).
- `xtask` and `testkit` are not shipped and may use every effect; `testkit` may also wait with a deadline.
- The lint table changes only with the maintainer's yes, in `Cargo.toml` and `src/pinned.rs` together.
- A later bug adds its lesson as a row of `LESSONS` (scopes, patterns, cause, fix), with a test. A pattern with `::`
  is a module, seen grouped or not; any other is a name.
- `tests/workflows.rs` holds the workflows of `.github/workflows/`: every action is pinned by its commit SHA with
  the tag as a comment, and no workflow sets `continue-on-error` or a variable that steers the build. In `ci.yml`, a
  job runs `cargo xtask gate` on no condition, and the job `gates`, the one required check, needs every other job
  and runs nothing but `test "$<variable>" = success` for each.
