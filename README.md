# Hypha

Hypha runs AI agents on one project as short jobs and keeps what they do in a shared graph of tasks and knowledge.
You say where the project stands and what to reach; Hypha's server gives each job to a fresh agent process, in the
role the graph calls for and with a brief written from the graph, and settles the job when the process ends, so that
no agent has to keep the books. You follow and steer it in the browser. Agents reach the graph through MCP (Model
Context Protocol, the standard by which agent harnesses call tools) or on the command line; every process opens the
same SQLite file.

## A first look

`hypha serve` opens the view. There you say where the project starts and what its target is, pick or write the
command that starts your agent for one job, and press Start. The same from the command line:

```
$ hypha add goal "Cut the import time below 2 s" --criterion "a 10k-row import takes under 2 s" --body "The importer reads 10k rows in 9 s."
added g-8e13 goal open v1 p2 "Cut the import time below 2 s"

$ hypha drive --command "<your agent's harness> {brief}" --agents 2 --start
DRIVE      on: 2 agents at once, 0 of 30 runs spent since the start
COMMAND    <your agent's harness> {brief}
MODEL      none: a role names its own, or the command needs none

$ hypha serve
hypha serve: open http://127.0.0.1:53124/#<token> in your browser; stop it there or with Ctrl+C
hypha serve: /home/me/shop: started a1
hypha serve: /home/me/shop: started a2, a3
```

The goal has no task yet, so the first agent gets the plan role and adds the steps as tasks. Each task that is ready
then goes to an agent in the work role, each finding a task leaves to one in the review role, and a goal whose tasks
are all settled to one in the rethink role, which marks it met or finds other ways. When nothing is left to start,
the server says what waits for you.

The view shows the goal as a map, from the start over its tasks to the target, with what each task left beside it:
drag a node, pan and zoom, and click a node to read it. It lists what needs you, with a form to answer an agent's
question, the agents that run, each with the time of its run as a bar, Stop and a Trace button, every run with how it
ended, the roles, the knowledge by kind, and every change as it happens. The page fits the window and each part
scrolls on its own. A trace opens as a pane in a dock at the bottom, beside the others you opened: one line for each
thing the agent said, called or got back, which opens on click, and a pane that follows the end only while you read
the end.

## Status

Hypha is ready for a first trial on one machine: install a release or build it from source, as [Setup](#setup) says.
What works:

- Every command of the [table below](#commands), on the command line and, for agents, as MCP tools.
- The server: `hypha serve` serves the view of every project you opened and starts the agents of each project that
  is on, a fresh one for each job, up to the project's number of agents at once and of runs for one start.
- Roles: plan, work, review and rethink, chosen from the state of the graph. A role says what its agent is told,
  which model it takes and which actions it may call; a project changes a role in the view, or in a file.
- Jobs: `hypha work <name>` gives a fresh agent process one job as a brief and settles it when the command ends, also
  when the agent left no result. Every run is kept, with its role, how it ended, what it left and what it wrote.
- The view: the map of a goal, the scheduler with Start and Pause, the agents and their traces, the roles, what
  needs you, the knowledge and the changes, for each project.
- Knowledge: agents and you record and change it with `hypha add` and `hypha update`, read it with `hypha show` and
  `hypha find`, and audit it with `hypha review`.
- An agent that you drive yourself, in a session of its own, still works beside the runs: it claims with
  `hypha next --claim`, saves where a task stands with `hypha checkpoint` and finishes it with `hypha conclude`.
- Tests run the built binary: five agents race for thirty tasks, each call a process of its own, and claim each task
  exactly once; an MCP client drives the server; `hypha serve` takes a goal from the plan to its review with a
  stand-in agent; a real browser follows a project in the view, drags a node, starts an agent and reads its trace.

Not yet: the project's own check of every result, a folder of its own for each run, the merge, your acceptance of a
goal, a text mirror of the graph, export and import, and keeping a retried call from acting twice. Of the
[plan](#plan), steps 0 and 1 are done, and of step 2 the scheduler, the roles, the review and the view.

## Setup

Install the latest release. On Linux and macOS:

```
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/tobiaswuerth/hypha/releases/latest/download/install.sh | sh
```

On Windows, in PowerShell:

```
irm https://github.com/tobiaswuerth/hypha/releases/latest/download/install.ps1 | iex
```

The script downloads the build for your system, checks it against the `SHA256SUMS` of the release and installs one
file: `~/.local/bin/hypha`, or `%LOCALAPPDATA%\Programs\hypha\hypha.exe`, whose folder it adds to your PATH. Run it
again to update. `HYPHA_VERSION` names another version than the latest, and `HYPHA_INSTALL` another folder. There is
a build for Windows on x64, for macOS 11 or later on Apple silicon and on Intel, and for Linux on x64 and arm64,
whatever the distribution. The binary needs nothing installed: it holds its C runtime on Windows and its C library on
Linux.

A [release](https://github.com/tobiaswuerth/hypha/releases) also holds the archives themselves, each with the binary,
the license and the licenses of the crates inside it. GitHub keeps a signed record of the workflow run that built
every file, and `gh attestation verify <file> --repo tobiaswuerth/hypha` checks a download against it.

To build Hypha from source instead, you need git, [rustup](https://rustup.rs) and a C compiler; `rust-toolchain.toml`
names the toolchain, which rustup fetches on the first build:

```
git clone https://github.com/tobiaswuerth/hypha
cd hypha && cargo install --locked --path crates/hypha
```

Then run `hypha init` in your project's folder. It creates the store, in `.hypha`, and says how to go on. It writes
nothing else: the instructions your project gives its agents stay yours, and an agent learns what Hypha wants of it
from the brief of its run.

Run `hypha serve` and open the address it prints. It lists the project it started in and every project you opened
before; open another by its folder, or create one there. For each project you set:

- the target, how to tell that it is reached, and the starting point: a goal with its criterion and its body;
- the command that starts your agent's harness for one job. It gets the brief in place of `{brief}` in its words,
  or the path of a file that holds it in place of `{file}`; a command with neither is refused. Prefer `{brief}`: a
  harness that guards against instructions hidden in files may refuse a prompt like "read this file and do what it
  says", and its agent then never sees its brief. `{model}` takes the
  model of the run's role, `{arguments}` the role's further arguments, and `{mcp}` the path of a file that names
  Hypha as the run's MCP server, for a harness that takes such a file. The view's Setup offers templates for this
  command from the file `templates.txt` in Hypha's home folder (the folder that holds the list of projects). Hypha
  creates it with defaults for some well-known harnesses the first time and never changes it again: it is yours.
  A line `[name]` starts a template, the lines under it are its command, and lines that start with `#` are comments.
  Choosing a template fills the command; other lets you type one;
- how many agents work at once, 1 unless set, and how many runs one start may spend, 30 unless set, so that a loop
  cannot spend without end. Several agents share one folder: give them tasks that touch different files until each
  run gets a folder of its own.

Start lets the server start agents for the project, and Pause stops it from starting more; agents that run finish
their job. `hypha drive` does the same from the command line.

A goal can also carry a check: a command of one line whose exit code tells whether the goal is reached, such as the
project's tests. You set it with `--check "<command>"` when you add the goal or with `hypha update <goal>`; agents can
neither set it nor mark a goal with a check met. While the project is on, the server starts the check of every open
goal in the project's folder, first when it is set and again once the graph has changed and a minute has passed, and
goes on serving and scheduling while it runs. The check counts by its own exit code, and whatever it leaves running
is ended with it: when it exits 0, the goal is met, and otherwise the planner reads what it said, and a check that
failed after the last planning round starts the next one. It runs without a
shell, so a script runs through its interpreter, as in `bash check.sh`. A check has 120 seconds, or what
`hypha drive --check-seconds` sets, at most 3600; then the server ends it and every process it started.

### Roles

Every few seconds the server reads each project that is on and starts `hypha work` for what is missing. The state of
the graph says which role a run gets:

| Role | Runs when | May call |
|---|---|---|
| plan | a goal has no open task, or nothing is ready and there is news | `show`, `find`, `add`, `update` |
| work | a task is ready | `show`, `find`, `add`, `conclude` |
| review | a finding of a settled task is not verified yet, and fewer than two reviews left it open | `show`, `find`, `update` |
| rethink | every task of a goal is settled and the goal is still open | `show`, `find`, `add`, `update` |

A role is what its agent is told, the model it takes, further arguments for its command, the actions it may call and
the minutes a run has, 5 unless set. The view shows the roles and edits them; an edited role is the file
`.hypha/roles/<name>.md` in the project, with lines `model:`, `arguments:`, `actions:` and `minutes:`, a line `---` and
the prompt below it, and Reset removes the file. A run
may call only its role's actions: its MCP server lists no other tool, and the command line refuses the others, as it
refuses `hypha serve`, `hypha work` and every command that is yours alone, so that an agent cannot change the
scheduler it runs under.

`hypha work <name>` runs one job with a fresh agent, and is what the server calls. It picks the job from the state of
the project: the task you name with `--task`, a claim that an earlier run of the name left, a ready task, findings to
review, or the planning. It claims the task before the command starts, sets `HYPHA_AGENT` and `HYPHA_ROLE` for it,
keeps what the command writes in `.hypha/runs/<number>.log`, and settles the job when the command ends: a task the
agent concluded or handed back stays as the agent left it, and one it left without a result goes back open with a
checkpoint that says how the run ended. A run has the minutes of its role: every answer from Hypha says how much time
is left and, once a fifth is left, to end now; when the time is up, Hypha ends the command. A task that a run left
unfinished goes to no other worker until a planning round has seen it: the planner splits it into parts, drops it,
or leaves it whole, and then a worker tries it again. A run whose agent never
called Hypha failed to start rather than at its task: its task goes back as it was, and after three such runs in a
row the scheduler stops starting agents and says what to check. After every second run
that leaves a task open, handed back or not, the task waits on a question to you that says what those runs left as the
reason, so that no task is tried without end. `hypha stop <name>` ends a run's command from anywhere, within seconds,
as Stop in the view does. Another command than the project's follows `--`.

The server keeps no state of its own, so it can stop and start at any moment. It keeps the list of your projects in
`~/.config/hypha/projects`, a folder to a line, or in the folder that `HYPHA_HOME` names; the command templates of
Setup are in `templates.txt` beside it.

### An agent you drive yourself

An agent in a session of its own reaches the graph through MCP. Register Hypha as an MCP server over stdio in its
harness: command `hypha`, arguments `mcp`, and the agent's name in `HYPHA_AGENT`, a name of its own for each agent.
The server looks for the project in the folder it starts in and the folders above it, as every command does: have
the harness start it in the project's folder. Not every harness passes its own environment on to the servers it
starts, so check that `hypha orient` names the agent under `YOU`. Without a name, the server acts under a nickname
such as `amber-fox-7k2q`, which lasts only as long as the process. When two processes act under one name, their
answers warn of it. On the command line, `HYPHA_AGENT` names the caller as well: an agent that works through a
terminal sets it there, and you set `HYPHA_AGENT=human` to claim a task yourself.

## Commands

| Command | Answers | For |
|---|---|---|
| `hypha init` | Create the project's store in the current folder | you |
| `hypha orient` | Where am I, and does anything need my attention? | agents and you |
| `hypha next` | What should I work on next? With --claim, take it | agents and you |
| `hypha show` | What does this node hold, and how is it linked? | agents and you |
| `hypha find` | Which nodes match these words or filters? | agents and you |
| `hypha add` | Record a goal, task, question, hypothesis, finding, decision, hint or summary | agents and you |
| `hypha update` | Change a node's fields, status or links | agents and you |
| `hypha checkpoint` | Save where my claimed task stands, so that anyone can go on from here | agents and you |
| `hypha conclude` | Finish my claimed task with its findings, or hand it back | agents and you |
| `hypha review` | What in the graph needs checking or fixing? | agents and you |
| `hypha status` | What are the agents doing, and what needs me? | you |
| `hypha hint` | Tell one agent or all of them what to look at | you |
| `hypha drive` | Start or pause this project's agents, and set how many work at once and with which command | you |
| `hypha stop` | End the command of an agent that hypha work started | you |

`hypha serve` and `hypha work` are described under [Setup](#setup). `hypha serve` prints its address, such as
`http://127.0.0.1:53124/#<token>`; open it, and stop the server there or with Ctrl+C. It listens on this machine
only, answers no address but `127.0.0.1` and `localhost`, and wants the token, which changes with every start.
`--port` picks the port, 0, the default, a free one; `--every` says how many seconds lie between two looks at the
projects, 3 unless given. Every 2 s the page reads the open project without writing to it, so it moves no agent's
cursor and takes no claim. An id opens what `hypha show --provenance` answers.

`hypha mcp` serves the agents' commands as tools over stdin and stdout, with a schema built from each command's
parameters. Every agent's harness starts its own; it renews the agent's claims every 5 minutes while it runs. The
environment variable `HYPHA_AGENT` names the agent, and `HYPHA_ROLE`, which `hypha work` sets, limits the tools to
the role's actions. Without a name a command acts as the human, and the server acts under a nickname such as
`amber-fox-7k2q`; `hypha next --claim`, `hypha checkpoint` and `hypha conclude` on the command line need the name,
and the human claims as `HYPHA_AGENT=human`. `hypha <command> --help` lists a command's parameters.

A claim lasts an hour from the command line and 15 minutes through MCP, renewed by every call and the heartbeat, and
5 minutes of grace follow before another agent may take the task. Each claim and takeover raises the task's fence.
The human takes over any claim; an agent takes over one that went an hour without a checkpoint. A refused write of an
agent whose claim was taken over keeps its checkpoint as a late one.

Every answer to an agent carries `SINCE YOUR LAST CALL`, at its end and in `orient` after `GOAL`: what others changed
since its last call, the hints sent to it, also those sent before its first call, and a warning when another process
acts under the same name. On the command line this needs `HYPHA_AGENT`; `init` and `hint` answer without it. `all`
names every agent and is no name to act under.

## Failure codes

A command that fails writes `error: <message> [<code>]` to stderr and exits with 1; an MCP tool answers with the
same text, marked as an error. The message names the fix, the code the kind of failure. What changed since the last
call follows on the next lines, unless the arguments were refused before the store was opened. Usage errors the
command line finds itself, such as an unknown flag or a word where a number belongs, print the parser's message and
usage without a code.

| Code | Means |
|---|---|
| `exists` | What is to be created exists already, such as a project in the folder or above it, or no free id is left |
| `missing` | What is asked for does not exist, such as a project in the folder or above it |
| `storage` | The store cannot be opened, read or written, stayed busy with other calls for 5 s, or a newer Hypha wrote it |
| `protocol` | The MCP session, the view or an agent's command could not start or broke off, such as on a port in use |
| `argument` | A value is malformed or unknown, such as a title of two lines or a status its kind does not have |
| `refused` | A rule forbids it, such as `init` in a git worktree, a `blocks` link that closes a cycle, or a verb outside the role of a run |
| `conflict` | The node changed since it was read, or its version is not the one given, or someone else claimed the task |
| `similar` | A node of the same kind with the same words exists already |

## Goal

An agent starts every session without memory, holds little context, can be cut off at any moment, and works beside
other agents it cannot ask. Hypha is where the project's state lives instead. From it, any agent learns in one call:

- what is to be done, who does it and what blocks it,
- what was found and on which evidence, and what is only believed so far,
- what was decided and why,
- what changed since this agent last looked.

It fits any kind of work (building, debugging, research, writing), any harness, and one agent as well as several.
You watch and steer through the same store, in the view.

## Scope

Hypha holds state and structure, and it runs the agents. It does no reasoning and calls no model: it starts your
agent's harness as a command. Whatever happens inside one run is the harness's business; whatever connects runs is
Hypha's.

| Hypha holds | Something else holds |
|---|---|
| Tasks, claims, findings, hypotheses, decisions and summaries, with their links and their history | Code, raw output and long documents: git and files |
| Conclusions, with pointers to the evidence | The evidence itself, and search in it: files and a search tool |
| What a project knows, shared by its agents | What one agent knows about you: the harness's own memory |
| Which job runs next, who works on what, and how each run ended | The run itself, its context, tools and model: the agent's harness |

Out of scope at first: agents on several machines and a store on a network share.

## Design

The store is the one place where state lives, and every process opens it directly: each command, each run, the
server. Nothing that drives the work keeps state of its own, so it can stop and start at any moment:

| What has to hold | How |
|---|---|
| The graph stays consistent | The same library in every process, in database transactions |
| No two agents get the same work | A claim is one atomic write; it expires unless its process renews it |
| The next job is the right one | The role and the job are computed from the graph, and you steer |
| A dead agent blocks nothing | Its claims run out, and its run stops beating |
| An agent knows what it needs | Its brief is written from the graph and its role when its run starts, and every answer tells what changed since its last call |
| An agent stays in its role | A run may call only its role's actions, as tools and on the command line alike |

Two conditions follow: the store lies on a local disk, and all agents run on one machine in the same operating system.

The graph holds eight kinds of node (goal, task, question, hypothesis, finding, decision, hint, summary) and typed
links between them (blocks, part of, derived from, supports, opposes, supersedes, answers, tests, relates). Its
rules:

- Knowledge is never edited or deleted. A correction is a new node that supersedes the old one, and what was derived
  from the old one is marked for review.
- A finished task leaves a finding, also when the finding is "tried, did not work".
- Done is not verified: someone other than the author, or a test, verifies. A goal's check is such a test, and Hypha
  runs it itself.
- A goal and a task say how to tell they are reached (`--criterion`). A task serves a goal and holds one step: one
  that serves none, or whose title joins steps with "and", is warned.
- Plans grow as the work goes: the planner adds at most three tasks at a time, each as much as one worker carries
  through in one run, and a worker adds none. A task that does not fit its run goes back to the planner, who splits
  it into parts (`--parent <task>`). A task waits on its open parts, then is ready again to check its own criterion.
- Every entry is small: a title of one line, a criterion of at most 240 characters, a body of at most 1,200 and a
  checkpoint note of at most 500. Longer material stays in files that refs point to.
- Every answer is small: ids and one line each, detail on request.
- The database is the one source of truth. Text exports are one-way.

Agents get the verbs that work on the graph as tools; the table of commands marks them "agents and you". A run gets
those of them that its role names. The command line has the same verbs, and more for you: `hypha init`,
`hypha status`, `hypha hint`, `hypha drive` and `hypha stop`.

[research.md](research.md) lists the papers behind these decisions, and what each one decided.

## Plan

| Step | Content | Proves |
|---|---|---|
| 0 | The store's tables, the graph's rules, the verbs on the command line, the view, tests with racing processes | The store is safe and the verbs suffice |
| 1 | Runs: a fresh agent process for each job, with a brief from the graph and a role for its kind, settled when it ends | No agent has to keep the books |
| 2 | The server: a scheduler beside the view that starts the runs in roles, a review by a second agent for every result, a worktree for each run, the project's own check, the merge | A goal's tasks get done and verified with nobody typing |
| 3 | Your acceptance of a goal, and its check as a job of its own | A goal goes from one sentence to met |
| 4 | Cycles: a record of every run, digests, new approaches when a goal stalls, tidying, a retrospective | The project learns from its own runs |
| 5 | Optional: agents on several machines, merging their stores | Several machines |

## Modules

The shipped crates are layers: each uses only crates above it in this list, and `Cargo.toml` says which, row by
row. `testkit` and `xtask` are not shipped.

### Module: domain

Takes values that the other crates observed and decides from them alone: the graph's kinds, statuses and relations
and their rules, ids, which tasks are ready and in which order, which concerns a store raises, and how answers and
failures read.
It is pure: no I/O, no clock, no environment, no dependencies.

Details: [crates/domain/README.md](crates/domain/README.md)

### Module: store

Creates, finds and opens the SQLite file `.hypha/store.db` of a project, also from its git worktrees, migrates its
tables, and reads and writes the graph in one transaction at a time: nodes, links, claims with leases and fences,
checkpoints, the change log, agents, runs and their traces, the project's settings, its role files, the planning
lease and full-text search, and the list of your projects.
It is the only shipped crate that touches the disk, and it decides nothing.

Details: [crates/store/README.md](crates/store/README.md)

### Module: app

Runs the use cases over a `Call` of values: check the arguments, observe with `store`, decide with `domain`, answer,
and tell the agent what changed since its last call.
Its table `VERBS` is the one list of what Hypha can do: the command line and the MCP tools are built from it, and the
table of commands above is held to it by a test.

Details: [crates/app/README.md](crates/app/README.md)

### Module: cli

Turns a command line into an `Invocation` and an outcome into a `Message`.
It prints nothing itself.

Details: [crates/cli/README.md](crates/cli/README.md)

### Module: mcp

Serves the verbs that agents get as MCP tools over stdin and stdout, and renews the agent's claims meanwhile.
One process serves one agent and ends when its client leaves.

Details: [crates/mcp/README.md](crates/mcp/README.md)

### Module: web

Serves the view of your projects in the browser over HTTP on `127.0.0.1`: the page, and calls that read a project,
run a verb in it, read a run's trace and read and write its roles through `app`, guarded by the address and a token.
It is the only crate that opens the network.

Details: [crates/web/README.md](crates/web/README.md)

### Module: hypha

The binary, and the edge of the program: it reads the arguments, the environment and the clock, draws the randomness,
passes them down as values, writes the answer and sets the exit code.

Details: [crates/hypha/README.md](crates/hypha/README.md)

### Module: testkit

Holds what the tests of several crates share.
No shipped code depends on it.

Details: [crates/testkit/README.md](crates/testkit/README.md)

### Module: xtask

Runs the gate, the checks every change must pass: clean files, format, the shape of the workspace, lints, and tests
that run every line and every function.

Details: [xtask/README.md](xtask/README.md)

## Development

```
cargo xtask setup
cargo xtask gate
```

`setup` installs what the gate needs beyond the toolchain: cargo-llvm-cov, and the page's tools of
`package-lock.json` with npm, which needs [Node.js](https://nodejs.org) 24 or later. `gate` runs five sessions and
stops at the first that fails: `files` (git tracks or ignores every file, and tracked text is clean), `fmt` (rustfmt,
and Biome for the page), `shape` (layers, pinned configuration, effects at the edge, declared modules, lessons of
earlier bugs), `lint` (clippy; Biome and the TypeScript compiler for the page) and `test` (every test passes and runs
every line and every function; the page's tests run every line, branch and function of it, and a browser test drives
the built binary in Chrome or Edge). A change is done when `gate` passes.

On GitHub:

- CI runs on every pull request and every push to main: the job `gate` runs `cargo xtask gate` on Linux, macOS and
  Windows, the job `workflows` checks the workflows with actionlint and zizmor, the job `licenses` holds every crate
  of `Cargo.lock` to crates.io and to the licenses of `deny.toml` with cargo-deny, and `gates`, the one required
  check, passes when all three do.
- Release, started by hand on main, publishes the version `Cargo.toml` names. It builds Hypha for the five targets,
  runs each binary and installs each archive with its install script, and then publishes the archives with their
  checksums, a signed record of the build and the notes of that version's section in `CHANGELOG.md`: every target or
  none. A pull request that changes what a release is made of runs it as a trial that publishes nothing.
- Audit runs every Monday and on demand: cargo-audit checks the crates of `Cargo.lock`, and npm the page's tools of
  `package-lock.json`, against the known advisories. A finding fails the run, which GitHub mails; it holds up no pull
  request.
- Dependabot opens a pull request once a month for the minor and patch updates of the crates, one for the page's
  tools and one for the actions, each a release at least 7 days old, and one for each major update but that of
  `@types/node`, which moves by hand with Node.js.

[AGENTS.md](AGENTS.md) holds the rules for changes, for agents and people alike.

## License

[MIT](LICENSE)
