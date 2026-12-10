# Working on Hypha

A change is done when `cargo xtask gate` ends with `xtask: passed`. Quote that line in your report.

Tests cover 100% of the code: every line and every function of every crate, `xtask` included. The gate fails at
one line or one function less, and no code is exempt.

[README.md](README.md) says what Hypha is to become. Before you change a crate, read its `README.md`.

## Where code goes

Decide in `domain`, act at the edge.

- `domain` decides from values: pure functions and immutable values.
- `store` observes and writes the disk. It decides nothing.
- `app` runs a use case: observe with `store`, decide with `domain`, answer.
- `cli`, `mcp` and `web` translate between the outside and `app`. `mcp` serves stdin and stdout itself and waits on a
  timer for the heartbeat. `web` alone opens the network, on `127.0.0.1`, and waits on a timer for slow requests and
  for the beat of the scheduler.
- `hypha`, the binary, reads the arguments and the environment, writes the streams and starts the agents' commands.

A function that needs the time, a random value or a setting takes it as a parameter. The binary reads the settings
once and passes them down in `Setting`, and the time and an entropy value in each `Call`.

## A change, step by step

1. Search the literature for what the change decides: a local index of papers where you have one (several phrasings,
   then the best hits and the papers related to them), the web where you do not. Add each paper that shaped a
   decision to [research.md](research.md): what it is about in one sentence with its DOI, and what it decided in Hypha.
   Done when every decision of the change rests on an entry there, or you can say that no paper fits.
2. Write a test of the behaviour in the crate's `tests/`, through public functions. Done when it fails for the
   reason you expect.
3. Change the code. Done when that test passes.
4. Run `git add -N <file>` for each new file, then `cargo xtask gate`. Done when it ends with `xtask: passed`.
5. A change a user can see gets a line under "Unreleased" in `CHANGELOG.md`. A change of what a crate does gets its
   `README.md` updated.

## A new verb

1. `app`: write the verb's module `crates/app/src/verbs/<name>.rs` with its `pub const` `Verb`: summary, whether
   agents get it, its tail, how it opens the store, its parameters and the function that runs it. Add its entry to
   `VERBS`. The command line has it from then on, and so does the MCP server when agents get it, with a schema built
   from the parameters.
2. `README.md`: add its row to the table of commands.
3. `crates/hypha/tests/steps/mod.rs`: add the calls that show the verb, each with a refusal, then write its contract
   snapshot with `HYPHA_ACCEPT=1 cargo test -p hypha --test contracts` and read the diff.

The verb reads the time and an entropy value from its `Call`, never from a clock: the binary passes both in for each
command, and `hypha mcp` receives the binary's `now` and `entropy` functions and calls them for each tool call.

Tests hold the command line, the MCP tools and the table to `VERBS`.

## A new role

A role says what one run is for: `hypha work` picks it from the state of the project and writes the agent's brief
from it. A project changes a role's prompt, model, arguments and actions in `.hypha/roles/<name>.md`; the code holds
what the role is unless such a file says otherwise.

1. `domain`: add its `pub const` `Profile` to `crates/domain/src/profiles.rs`: name, summary, when it runs, what its
   agent is doing, the heading of its brief, its rules, its endings and the actions it may call. Add it to
   `PROFILES`, give it its `Occasion`, and say in `fitting` which occasion calls for it.
2. `app`: in `crates/app/src/jobs.rs`, `assign` says which state of the graph is its occasion and gives the role
   its matter, and `settle` says what the end of its run leaves. In `crates/app/src/schedule.rs`, the picture of a
   project counts the runs it calls for.
3. `README.md`: add its row to the table of roles.

A run may call only the actions of its role: `perform` refuses the others, and the MCP server lists none of them.
A verb that changes what the scheduler does is not for agents (`agents: false`), so that no role can name it.

## The page

The view's page lives in `crates/web/page`: JavaScript modules and CSS, built into the binary, with no framework
and no build step.

- `model.js`, `runs.js`, `detail.js`, `graph.js`, `events.js`, `digest.js`, `tiles.js`, `zones.js`, `hiding.js` and
  `stored.js` decide from values and know no DOM: what the sections show, what the agents and runs are doing and what
  the Node tab shows of a node, where the nodes of the map stand, what a trace says in short (`events.js` its lines as
  events, `digest.js` those as milestones), and the layout of the panels (`zones.js` where a drop lands and how a border
  moves, `hiding.js` which panels hide and where one comes back, `stored.js` how a stored layout is read). The map's
  layout lives in `cells.js`, `rank.js`, `nest.js`, `order.js`, `place.js`, `dummies.js` and `layered.js` (layers, the
  frames of the goals in the rows, order within a row, places across, the dummy points of long wires, and all of them
  joined), and `pack.js` lays each top goal out on its own and packs them in rows; `homes.js`, `folds.js`, `notes.js`,
  `shapes.js` and `gather.js` say which goals the map draws and which goal holds a task, which goals are folded into
  one node and what the map keeps of its choices, which notes become nodes, how each is drawn and which nodes and arcs
  the map lays out; `route.js` makes the curve of a wire and `sight.js` what lies about the view and when text is drawn.
  `draw.js` builds the elements, `lists.js` the projects and the lists of needs, knowledge and activity, `glyphs.js`
  the nodes, frames and wires of the map, `sheet.js` the map's drawing with its pan, zoom and drag, `map.js` its
  choices (fold, notes, pack, fit, focus) and where it centres, `panels.js` the agents, the goals and the runs, `frame.js` the tabs, the folds and the menu of panels, `dock.js` the dock of traces with `rows.js` their rows and `pinning.js` how a pane follows its end. `api.js` calls the server, `traces.js` opens and reads traces, `nodetab.js` draws the Node tab, `acts.js` holds the
  actions that change a project, `settings.js` the Settings dialog (the scheduler, your default, the roles, the layout,
  the server), `bar.js` the controls of the scheduler in the bar, `projects.js` shows the form to open a project and
  opens, creates, chooses and forgets projects, `app.js` the state and the
  start, and `main.js` starts the page on its window.
- A module imports only modules named before it in that list, which `tests/order.test.js` holds; what it needs of
  `app.js` it calls through `view.acts`.
- Every element is built from text with `el(...)`, never from markup, so that nothing an agent writes runs in the
  browser.
- Types are JSDoc and `types.d.ts`, checked strictly by `tsc`. A JSDoc block holds type tags only (`@param`, `@type`,
  `@typedef`, ...), each with its type and at most one name: prose there is a comment, and what it would say belongs in
  a name, a type or the README. `types.d.ts` gathers the declarations of `types/`:
  `answers.d.ts` the JSON the view answers, `flowing.d.ts` that of the flow, `layout.d.ts` the layout and `view.d.ts`
  the state of the page. `tests/fixture.json` is what `/api/look` answers for the sample project of `crates/web/tests/contract.rs`. When that
  answer changes on purpose, run `HYPHA_ACCEPT=1 cargo test -p hypha-web --test contract`, read the fixture's diff,
  and change the types and the page to it.
- A test of the page goes in `crates/web/page/tests/`, a file per subject, through `opened(routes)` with the fake
  host of `tests/fake.js` and the helpers of `tests/dom.js` that read and press the page, or through a module that
  knows no DOM.
- No `<label>` wraps a button: a click on its words would press the button. A label names its field with `for`.
- The browser test, `tests/browser.e2e.js`, drives the built binary in Chrome or Edge; `HYPHA_BROWSER` names another
  Chromium-based browser.
- Every file of `page/` but `types.d.ts` and `types/` is served: add it to `PAGES` in `crates/web/src/routes.rs`.

## The gate

`cargo xtask gate` runs six sessions, the fast ones first, and stops at the first that fails. `cargo xtask <session>`
runs one.

| Session | Holds |
|---|---|
| `files` | git tracks or ignores every file; tracked text has no byte order mark, conflict marker, path into your home folder or UTF-8 read in another encoding and saved again, ends with a newline and stays under 512 KiB |
| `fmt` | `cargo fmt --all --check`; Biome's format of the page |
| `shape` | each crate's dependencies to its layer row; the pinned configuration; each effect in its home crate; every file declared by a `mod` line; the lessons of earlier bugs; no comments, no silenced lint, no file over 400 lines, the page's scripts, styles, markup, declarations and tests included |
| `lint` | `cargo clippy --workspace --all-targets --locked` against the lint table; Biome's lints of `biome.jsonc` and the TypeScript compiler of `tsconfig.json` over the page, warnings as errors |
| `inputs` | git tracks every file the build reads, as the compiler's lists of what each unit read name them |
| `test` | every test passes, and the tests run every line and every function (`cargo llvm-cov`); the page's tests run every line, branch and function of it (`node --test`); a browser test drives the built binary |

## When a check fails

Each finding says what to change: change the code. The lint table and `[workspace.metadata.layers]` in `Cargo.toml`,
and the rules in `xtask`, change only with the maintainer's approval; the lint table together with its copy in
`xtask/src/pinned.rs`. So does the one entry of `.cargo/config.toml` that passes flags to the compiler, the one that
links the C runtime into `hypha.exe`, together with its copy there. When you think a check is wrong, stop and ask.

What the checks do not say for themselves:

- Hypha works with any agent harness. Code, docs, tests, pull requests and commit messages name no harness, model,
  personal tool or machine of whoever works on it; a docs test catches the names of harnesses and models.
- Names, types and tests carry the meaning. The code holds no comments.
- A message to a user or an agent names the fix: `no project in <folder> or above it: run hypha init ...`.
- Tests return `Result` and use `?`, since `unwrap`, `expect` and `panic!` are denied in tests too.
- Nothing is indexed with `[]`: code uses `.get(..)`, `.first()`, `split_at_checked` or `.chars().take(n)`, tests
  `.first().ok_or(..)?` or a slice pattern.
- A test that needs a folder takes it from `hypha_testkit::fresh!("<name>")`: a folder outside the repository, kept
  apart per checkout and per crate.
- A test reads no clock and does not sleep: it passes the time in as a value, or waits for the outcome (joins the
  thread, waits on the child). A later bug adds its lesson as a row of `LESSONS` in `xtask/src/lessons.rs`.
- Cargo runs with `--locked`: a change of dependencies commits its `Cargo.lock`.
- Coverage counts lines and functions. A closure or a `?` on a line of its own is a line, and a closure that never
  runs is a function: write the test that takes that path, or map errors with a named function
  (`.map_err(storage)`) that other tests already run.

## Pins moved by hand

Dependabot moves the crates, the page's tools and the actions once a month. Move these by hand, each to a release at
least 7 days old:

| Pin | Where |
|---|---|
| Rust toolchain | `rust-toolchain.toml` |
| Node.js | `engines` and the major of `@types/node` in `package.json`, `node-version` in `.github/workflows/ci.yml` and `audit.yml` |
| cargo-llvm-cov | `SETUP` in `xtask/src/gate.rs` |
| actionlint, with its sha256 | job `workflows` in `.github/workflows/ci.yml` |
| zizmor | job `workflows` in `.github/workflows/ci.yml` |
| cargo-audit | `.github/workflows/audit.yml` |
| cargo-deny, with its sha256 | job `licenses` in `.github/workflows/ci.yml` |
| cargo-about, with its sha256 | job `plan` in `.github/workflows/release.yml` |

## A release

The maintainer starts a release. You prepare its pull request and start nothing.

1. In `CHANGELOG.md`, rename `## Unreleased` to `## <version> - <date>` and put an empty `## Unreleased` above it. For
   a later version than the one `Cargo.toml` names, set `version` under `[workspace.package]` and commit the
   `Cargo.lock` the next build writes.
2. Merge that, and wait for CI on main.
3. The maintainer starts the workflow Release on main: Run workflow on its page under Actions, or
   `gh workflow run release.yml`. It refuses another branch than main, a commit CI has not passed, a version that has
   its tag already and a changelog without that section, each with the fix. It publishes every target or none, and
   then installs the release on each system as the README says.

What a release is made of:

- `.github/workflows/release.yml` builds, checks, packs and publishes; `release/` holds the two install scripts and
  the template of the notices. A pull request that changes one of them, `.cargo/config.toml`, `about.toml`,
  `Cargo.lock` or `rust-toolchain.toml` runs the workflow as a trial that publishes nothing: read its result before
  you merge.
- The binary needs nothing installed, and the workflow holds each build to it: musl on Linux, macOS from version 11
  on, and on Windows the C runtime linked in by `.cargo/config.toml`, so that no build imports a Visual C++ DLL.
- `deny.toml` and `about.toml` name the licenses a crate may have. They change only with the maintainer's approval,
  both together.
- A released step of `LAYOUT` is never edited: a test holds each step to its copy in `crates/store/tests/layouts`,
  byte for byte. What the store needs next is a new step, with its copy as the next file there.

## Setup

`cargo xtask setup`, once, and again when `package-lock.json` changes. It needs rustup, a C compiler, Node.js 24 or
later and the network; the browser test needs Chrome or Edge.
