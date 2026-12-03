# Hypha

Hypha runs AI agents on one project as short jobs and keeps what they do in a shared graph of tasks and knowledge.
Each job goes to a fresh agent process with a brief written from the graph, and Hypha settles the job when the
process ends, so that no agent has to keep the books. Agents and you reach the graph on the command line, or through
MCP (Model Context Protocol, the standard by which agent harnesses call tools); every process opens the same SQLite
file.

## A first look

You set a goal and its tasks, each with how to tell it is reached; an agent claims the best ready task, works, and
leaves a finding:

```
$ hypha add goal "Cut the import time below 2 s" --criterion "a 10k-row import takes under 2 s" --area import
added g-hgs7 goal open v1 p2 "Cut the import time below 2 s"

$ hypha add task "Profile the importer" --parent g-hgs7 --criterion "a profile names the slowest step"
added t-syz3 task open v1 p2 "Profile the importer"
linked     part_of g-hgs7

$ HYPHA_AGENT=a hypha next --claim
claimed t-syz3 with fence 1
t-syz3 task claimed v2 p2 "Profile the importer"
area       import
by         human · just now
claimed    by a · 1 h left · fence 1
done when  a profile names the slowest step
links out  part_of g-hgs7 goal open import "Cut the import time below 2 s"
SINCE YOUR LAST CALL  first call of a: what others change from now on shows here

$ HYPHA_AGENT=a hypha conclude --finding "Row-by-row inserts take 80% of the import time" --refs bench/import_10k.txt
concluded t-syz3 task done v3 p2 "Profile the importer"
findings   f-a95f finding stated import "Row-by-row inserts take 80% of the import time"
SINCE YOUR LAST CALL  nothing new
```

`hypha status` then lists the finding under `NEEDS YOU`, with the command that verifies it. An agent in a harness
makes the same calls as MCP tools.

`hypha work` does the claiming for the agent. It takes the best ready task, starts the command you give with the
task as its brief, and settles the task when the command ends:

```
$ hypha work a -- <your agent's harness> "Read {file} and do what it says"
running a: <your agent's harness> Read {file} and do what it says (hypha stop a ends it)
a works on t-syz3 "Profile the importer"
a ended with exit code 0
a concluded t-syz3
```

## Status

Hypha is ready for a first trial with a few agents on one machine. Nothing is released yet: you build it from
source, as [Setup](#setup) says. What works:

- Every command of the [table below](#commands), on the command line and, for agents, as MCP tools. `hypha init`
  creates a project's store and says how to put an agent to work; `hypha orient` briefs an agent on its claims, the
  goals, what others work on, what is ready and what needs attention.
- The server: `hypha serve -- <command>` serves the view and starts a fresh agent for each job of the project, up to
  a number of workers and of runs.
- Jobs: `hypha work <name> -- <command>` gives a fresh agent process one job as a brief, the best ready task or the
  planning when nothing is ready, and settles it when the command ends, also when the agent left no result.
- Work: agents claim with `hypha next --claim`, save where a task stands with `hypha checkpoint` and finish it with
  `hypha conclude`; claims expire unless renewed. When nothing is ready, or a goal has no open task, one agent at a
  time plans what comes next, in a few broad steps; a step too big for one claim is split into parts by whoever
  claims it.
- Knowledge: agents and you record and change it with `hypha add` and `hypha update`, read it with `hypha show` and
  `hypha find`, and audit it with `hypha review`.
- You watch with `hypha status` and steer with `hypha hint`. Every answer to an agent tells what changed since its
  last call.
- You follow every project live in the browser with `hypha web`: open or create a project by its folder, and see
  what needs you, what each agent works on and its last checkpoint, the goals with their tasks by lane, the
  knowledge by kind, and every change as it happens.
- Tests run the built binary: five agents race for thirty tasks, each call a process of its own, and claim each task
  exactly once; an MCP client drives the server; two agents and the human work through a goal on the command line;
  a real browser follows a project in the web view while an agent changes it.

Not yet: a check and a review of every result, a folder of its own for each run, the merge, your inbox in the page,
a text mirror of the graph, export and import, steering from the web view, and keeping a retried call from acting
twice. Of the [plan](#plan), step 0 and step 1 are done and step 2 has begun: `hypha serve` starts the runs. What
came before, agents that claim, checkpoint and conclude by themselves, still works, and goes as its replacements
land.

## Setup

Hypha needs git, [rustup](https://rustup.rs) and a C compiler; `rust-toolchain.toml` names the toolchain, which
rustup fetches on the first build. Build and install it:

```
git clone https://github.com/tobiaswuerth/hypha
cd hypha && cargo install --locked --path crates/hypha
```

Then run `hypha init` in your project's folder. It creates the store, in `.hypha`, and says how to go on. It writes
nothing else: the instructions your project gives its agents stay yours, and an agent learns what Hypha wants of it
from the brief of its run. Give the project a goal with `hypha add goal "<what success means>" --criterion "<how to
tell>"`, and let an agent work on it with `hypha work`, as described below.

An agent that you drive yourself, in a session of its own, reaches the graph through MCP. Register Hypha as an MCP
server over stdio in its harness: command `hypha`, arguments `mcp`, and the agent's name in `HYPHA_AGENT`, a name of
its own for each agent. The server looks for the project in the folder it starts in and the folders above it, as
every command does: have the harness start it in the project's folder. Not every harness passes its own environment
on to the servers it starts, so check that `hypha orient` names the agent under `YOU`. Without a name, the server
acts under a nickname such as `amber-fox-7k2q`, which lasts only as long as the process. When two processes act under
one name, their answers warn of it.
On the command line, `HYPHA_AGENT` names the caller as well: an agent that works through a terminal sets it there,
and you set `HYPHA_AGENT=human` to claim a task yourself.

`hypha run <name> -- <command>` starts an agent in the terminal you are in: it runs the command that starts your
agent's harness, with `HYPHA_AGENT` set to the name, keeps a record of the run while it beats, and says how the
command ended. `hypha stop <name>` ends the command from anywhere: the next beat, within seconds, ends the process,
since asking a running agent to stop does not reliably stop it. The agent's claims stay until their leases run out,
so that another agent can take over its tasks. Ctrl+C in that terminal ends `hypha run` together with the command it
watches.

`hypha work <name> -- <command>` runs one job with a fresh agent, and is what a scheduler will call. It picks the job
from the state of the project: the task you name with `--task`, a claim that an earlier run of the name left, the
best ready task, or, when nothing is ready or a goal has no open task, the planning. Each kind of job has a profile,
which says in the brief what the agent is for and how it ends: `work` does one task, `plan` adds the next steps of
the goals and works on none. The command gets the brief in place of `{brief}` in its words, or the path of a file
that holds it in place of `{file}`; a command with neither is refused. `hypha work` claims the task before the
command starts, watches it as `hypha run` does, and settles the job when it ends: a task the agent concluded or
handed back stays as the agent left it, and one it left without a result goes back open with a checkpoint that says
how the run ended. When there is nothing to do, no command starts. Hypha keeps every run with how it ended and what
it left. After every second run that leaves a task without a result, the task waits on a question to you, so that no
task is tried without end.

`hypha serve -- <command>` is the server: it serves the view as `hypha web` does and, given the command that starts
an agent for one job, runs the scheduler beside it. Every few seconds the scheduler reads the project and starts
`hypha work` for what is missing: a worker for each ready task that a free slot can take, and one planner when a goal
has no open task or nothing is ready and there is news to plan from. It keeps no state of its own, so it can stop and
start at any moment. `--workers` says how many agents work at once, 1 unless given; several workers share one
folder, so give them tasks that touch different files until each run gets a folder of its own. `--runs` says how many
runs it starts before it pauses, 30 unless given, so that a loop cannot spend without end; `--every` says how many
seconds lie between two looks, 5 unless given. Without a command it serves the view alone.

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
| `hypha stop` | End the command that hypha run started for an agent | you |

`hypha mcp` serves the agents' commands as tools over stdin and stdout, with a schema built from each command's
parameters. Every agent's harness starts its own; it renews the agent's claims every 5 minutes while it runs. The
environment variable `HYPHA_AGENT` names the agent. Without it a command acts as the human, and the server acts under
a nickname such as `amber-fox-7k2q`; `hypha next --claim`, `hypha checkpoint` and `hypha conclude` on the command
line need the name, and the human claims as `HYPHA_AGENT=human`. `hypha <command> --help` lists a command's
parameters.

`hypha web` serves a live view of your projects in the browser and prints its address, such as
`http://127.0.0.1:53124/#<token>`; open it, and stop the view there or with Ctrl+C. It listens on this machine only,
answers no address but `127.0.0.1` and `localhost`, and wants the token, which changes with every start. Open a
project by its folder, or create one there; the page keeps the folders you opened and shows the project `hypha web`
started in. Every 2 s it reads the project without writing to it, so it moves no agent's cursor and takes no claim:
what needs you, the agents with their claims and last checkpoints, the goals with their tasks as ready, working,
blocked and done, the knowledge by kind, and the newest changes first. An id opens what `hypha show --provenance`
answers. `--port` picks the port, 0, the default, a free one.

New agent, in the agents of a project, opens a terminal that runs `hypha run <name> -- <command>` in the project's
folder, and each agent that runs shows its command with Stop, which ends it. The command is the one that starts your
agent's harness, with its flags, given in `HYPHA_COMMAND` when `hypha web` starts; without it, New agent says to set
it. `HYPHA_TERMINAL` names another terminal, as words with `{hypha}`, `{name}`, `{folder}` and `{command}` in them;
`{folder}` serves a terminal that does not open in the folder it is started in. Without it, Windows opens a console
with `start`, macOS a Terminal window and Linux `x-terminal-emulator`. A name takes letters, digits, `-` and `_`.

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
| `protocol` | The MCP session or the web view could not start or broke off, such as on a port in use |
| `argument` | A value is malformed or unknown, such as a title of two lines or a status its kind does not have |
| `refused` | The graph's rules forbid it, such as `init` in a git worktree or a `blocks` link that closes a cycle |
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
You watch and steer through the same store.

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

The store is the one place where state lives, and every process opens it directly: each command, each run, the web
view. Nothing that drives the work keeps state of its own, so it can stop and start at any moment:

| What has to hold | How |
|---|---|
| The graph stays consistent | The same library in every process, in database transactions |
| No two agents get the same work | A claim is one atomic write; it expires unless its process renews it |
| The next job is the right one | An agenda computed from the graph, and you |
| A dead agent blocks nothing | Its claims run out, and its run stops beating |
| An agent knows what it needs | Its brief is written from the graph when its run starts, and every answer tells what changed since its last call |

Two conditions follow: the store lies on a local disk, and all agents run on one machine in the same operating system.

The graph holds eight kinds of node (goal, task, question, hypothesis, finding, decision, hint, summary) and typed
links between them (blocks, part of, derived from, supports, opposes, supersedes, answers, tests, relates). Its
rules:

- Knowledge is never edited or deleted. A correction is a new node that supersedes the old one, and what was derived
  from the old one is marked for review.
- A finished task leaves a finding, also when the finding is "tried, did not work".
- Done is not verified: someone other than the author, or a test, verifies.
- A goal and a task say how to tell they are reached (`--criterion`). A task serves a goal and holds one step: one
  that serves none, or whose title joins steps with "and", is warned.
- Plans grow as the work goes: a goal gets a few broad steps, and a step too big is split into parts (`--parent
  <task>`) by whoever claims it. A task waits on its open parts, then is ready again to check its own criterion; a
  claim held for over two hours is flagged for splitting.
- Every entry is small: a title of one line, a criterion of at most 240 characters, a body of at most 1,200 and a
  checkpoint note of at most 500. Longer material stays in files that refs point to.
- Every answer is small: ids and one line each, detail on request.
- The database is the one source of truth. Text exports are one-way.

Agents get the verbs that work on the graph as tools; the table of commands marks them "agents and you". The command
line has the same verbs, and more for you: `hypha init`, `hypha status` and `hypha hint`.

[research.md](research.md) lists the papers behind these decisions, and what each one decided.

## Plan

| Step | Content | Proves |
|---|---|---|
| 0 | The store's tables, the graph's rules, the verbs on the command line, the web view, tests with racing processes | The store is safe and the verbs suffice |
| 1 | Runs: a fresh agent process for each job, with a brief from the graph and a profile for its kind, settled when it ends | No agent has to keep the books |
| 2 | The server: a scheduler beside the web view that starts the runs, a worktree for each, the project's own check and a review by a second agent for every result, the merge, your inbox | A goal's tasks get done and verified with nobody typing |
| 3 | Planning and the check of a goal as jobs, and your acceptance of a goal | A goal goes from one sentence to met |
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
checkpoints, the change log, agents, the planning lease and full-text search.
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

Serves a live view of projects in the browser over HTTP on `127.0.0.1`: the page, and calls that read and create
projects through `app`, guarded by the address and a token.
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
  Windows, the job `workflows` checks the workflows with actionlint and zizmor, and `gates`, the one required check,
  passes when both do.
- Audit runs every Monday and on demand: cargo-audit checks the crates of `Cargo.lock`, and npm the page's tools of
  `package-lock.json`, against the known advisories. A finding fails the run, which GitHub mails; it holds up no pull
  request.
- Dependabot opens a pull request once a month for the minor and patch updates of the crates, one for the page's
  tools and one for the actions, each a release at least 7 days old, and one for each major update but that of
  `@types/node`, which moves by hand with Node.js.

[AGENTS.md](AGENTS.md) holds the rules for changes, for agents and people alike.

## License

[MIT](LICENSE)
