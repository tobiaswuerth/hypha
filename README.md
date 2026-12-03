# Hypha

Hypha is a shared graph of tasks and knowledge for AI agents that work in parallel on one project. Each agent uses it
as one tool among others, through MCP (Model Context Protocol, the standard by which agent harnesses call tools) or
on the command line. It needs no server: every agent's process opens the same SQLite file.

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

## Status

Hypha is ready for a first trial with a few agents on one machine. Nothing is released yet: you build it from
source, as [Setup](#setup) says. What works:

- Every command of the [table below](#commands), on the command line and, for agents, as MCP tools. `hypha init`
  creates a project's store and says how to set up the agents; `hypha orient` briefs an agent on its claims, the
  goals, what others work on, what is ready and what needs attention.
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

Not yet: a text mirror of the graph, export and import, steering from the web view, and keeping a retried call from
acting twice. Of the [plan](#plan), steps 0 and 1 are done, with the web view as the live status, step 2 except the
text mirror, and of step 3 the web view.

## Setup

Hypha needs git, [rustup](https://rustup.rs) and a C compiler; `rust-toolchain.toml` names the toolchain, which
rustup fetches on the first build. Build and install it:

```
git clone https://github.com/tobiaswuerth/hypha
cd hypha && cargo install --locked --path crates/hypha
```

Then run `hypha init` in your project's folder. It creates the store and sets the project up for agents:

- `AGENTS.md` gains a Hypha section, the steps every agent follows, between `<!-- hypha:start -->` and
  `<!-- hypha:end -->`; text already in the file stays as it is. The MCP server gives agents the same steps when they
  connect. When the project has a `CLAUDE.md` that does not name `AGENTS.md`, init says to add the line `@AGENTS.md`
  to it, since Claude Code then reads `CLAUDE.md` alone.
- `.mcp.json`, unless the project has one, registers Hypha's MCP server for Claude Code, which asks once before it
  starts it:

  ```json
  { "mcpServers": { "hypha": { "command": "hypha", "args": ["mcp"], "env": { "HYPHA_AGENT": "${HYPHA_AGENT:-}" } } } }
  ```

- `.claude/settings.json`, unless the project has one, gives Claude Code three hooks, so that agents keep Hypha
  current without relying on memory. Each session starts with `hypha orient`, also after its context was compacted,
  so that the agent sees what it holds. Before each edit with Claude Code's file tools, `hypha guard` refuses a named
  agent that holds no live claim, and at the end of each turn, `hypha guard --stop` refuses one whose claim has gone
  ten minutes without a checkpoint; each refusal names the command that clears it. A session without `HYPHA_AGENT`,
  a person at work, passes, and so does every action when the store cannot be read. When the project has settings of
  its own, init shows the hooks to add to them.

Start each agent in the project's folder with a name of its own in `HYPHA_AGENT`, such as `HYPHA_AGENT=a claude`.
Another harness registers the server itself: command `hypha`, arguments `mcp`, and the agent's name in
`HYPHA_AGENT`. The server looks for the project in the folder it starts in and the folders above it, as every command
does: have the harness start it in the project's folder. Not every harness passes its own environment on to the
servers it starts, so check that `hypha orient` names the agent under `YOU`. Without a name, the server acts under a
nickname such as `amber-fox-7k2q`, which lasts only as long as the process. When two processes act under one name,
their answers warn of it.

`hypha run <name> -- <command>` starts an agent in the terminal you are in: it runs the command, such as `claude`,
with `HYPHA_AGENT` set to the name, keeps a record of the run while it beats, and says how the command ended.
`hypha stop <name>` ends the command from anywhere: the next beat, within seconds, ends the process, since asking a
running agent to stop does not reliably stop it. The agent's claims stay until their leases run out, so that another
agent can take over its tasks. Ctrl+C in that terminal ends `hypha run` together with the command it watches.

On the command line, `HYPHA_AGENT` names the caller as well: an agent that works through a terminal sets it there,
and you set `HYPHA_AGENT=human` to claim a task yourself.

## Commands

| Command | Answers | For |
|---|---|---|
| `hypha init` | Create the project in the current folder and set it up for agents | you |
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
| `hypha guard` | Answer Claude Code's hooks: a named agent edits only under a live claim, and stops only after a checkpoint | you |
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

New agent, in the agents of a project, opens a terminal that runs `hypha run <name> -- claude` in the project's folder,
and each agent that runs shows its command with Stop, which ends it. `HYPHA_COMMAND` names another command, such as
`codex`, and `HYPHA_TERMINAL` another terminal, as words with `{hypha}`, `{name}`, `{folder}` and `{command}` in them,
like `wt -d {folder} {hypha} run {name} -- {command}` for Windows Terminal. Without it, Windows opens a console with
`start`, macOS a Terminal window and Linux `x-terminal-emulator`. A name takes letters, digits, `-` and `_`.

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

Hypha holds state and structure. It does no reasoning and calls no model.

| Hypha holds | Something else holds |
|---|---|
| Tasks, claims, findings, hypotheses, decisions and summaries, with their links and their history | Code, raw output and long documents: git and files |
| Conclusions, with pointers to the evidence | The evidence itself, and search in it: files and a search tool |
| What a project knows, shared by its agents | What one agent knows about you: the harness's own memory |
| Who works on what | Starting, stopping and showing agents: the harness and your terminals |

Out of scope at first: agents on several machines, a store on a network share, and runs that nobody attends. These
need a server or a dispatcher, which can be added over the same core.

## Design

No server is needed, because its jobs move elsewhere:

| A server's job | Where it goes |
|---|---|
| Keep the graph consistent | The same library in every process, in database transactions |
| Hand out work without collisions | A claim is one atomic write; it expires unless its process renews it |
| Decide what comes next | An agenda computed from the graph, and you |
| Notice dead agents | Their claims run out |
| Tell agents the news | Every answer tells what changed since that agent's last call |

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
| 0 | The store's tables, the graph's rules, the verbs on the command line, tests with racing processes | The store is safe and the verbs suffice |
| 1 | The verbs as MCP tools, claims that renew themselves, what changed in every answer, hints, a live status | Three agents work in parallel without collisions |
| 2 | Text mirror, pointers to evidence, provenance, retraction, verification, summaries, `review` | Knowledge stays findable and correct as it grows |
| 3 | Web view, helpers for ideas, hooks for harnesses | You stay oriented, and ideas stay diverse |
| 4 | Optional: a server over HTTP, a dispatcher that starts agents, merging stores of several machines | Runs that nobody attends, and several machines |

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
