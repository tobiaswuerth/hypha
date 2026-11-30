# Hypha

Hypha is a shared graph of tasks and knowledge for AI agents that work in parallel on one project. Each agent uses it
as one tool among others, through MCP (Model Context Protocol, the standard by which agent harnesses call tools) or
on the command line. It needs no server: every agent's process opens the same SQLite file.

## Status

A scaffold. The workspace, its gate and one path through every layer exist: `hypha init` creates a project's store,
and `hypha orient` briefs on it, on the command line and as an MCP tool. The graph is not built yet; the sections
"Goal", "Scope" and "Design" say what it is to become, "Plan" in which order.

## Goal

An agent starts every session without memory, holds little context, can be cut off at any moment, and works beside
other agents it cannot ask. Hypha is where the project's state lives instead. From it, any agent learns in one call:

- what is to be done, who does it and what blocks it,
- what was found and on which evidence, and what is only believed so far,
- what was decided and why,
- what changed since this agent last looked.

It has to fit any kind of work (building, debugging, research, writing), any harness, and one agent as well as
several. You watch and steer through the same store.

## Scope

Hypha holds state and structure. It does no reasoning and calls no model.

| Hypha holds | Something else holds |
|---|---|
| Tasks, claims, findings, hypotheses, decisions and summaries, with their links and their history | Code, raw output and long documents: git and files |
| Conclusions, with pointers to the evidence | The evidence itself, and search in it: a tool such as [sift](https://github.com/tobiaswuerth/sift) |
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
| Tell agents the news | Every answer ends with what changed since that agent's last call |

Two conditions follow: the store lies on a local disk that no sync client touches, and all agents run on the same
side of the border between Windows and WSL.

The graph is to hold eight kinds of node (goal, task, question, hypothesis, finding, decision, hint, summary) and
typed links between them (blocks, part of, derived from, supports, opposes, supersedes, answers, tests, relates).
Its rules:

- Knowledge is never edited or deleted. A correction is a new node that supersedes the old one, and what was derived
  from the old one is marked for review.
- A finished task leaves a finding, also when the finding is "tried, did not work".
- Done is not verified: someone other than the author, or a test, verifies.
- Every answer is small: ids and one line each, detail on request.
- The database is the one source of truth. Text exports are one-way.

Agents are to get nine tools: `orient`, `next`, `show`, `find`, `add`, `update`, `checkpoint`, `conclude` and
`review`. The command line has the same verbs, and more for you: a live status, hints to agents, a web view.

## Commands

| Command | Answers | For |
|---|---|---|
| `hypha init` | Create the project's store in the current folder | you |
| `hypha orient` | Where am I, and does anything need my attention? | agents and you |

`hypha mcp` serves the agents' commands as tools over stdin and stdout. Every agent's harness starts its own. The
environment variable `HYPHA_AGENT` names the agent.

## Setup

Hypha needs [rustup](https://rustup.rs) and a C compiler; `rust-toolchain.toml` names the toolchain, which rustup
fetches on the first build.

```
cargo install --locked --path crates/hypha
hypha init
```

Run `hypha init` in the project's folder. Then register the server in each harness. Hermes takes it in a profile's
`config.yaml`:

```yaml
mcp_servers:
  hypha:
    command: hypha
    args: [mcp]
    env:
      HYPHA_AGENT: a
```

Claude Code takes the same three values in the project's `.mcp.json`.

## Modules

The shipped crates are layers: each uses only crates above it in this list, and `Cargo.toml` says which, row by
row. `testkit` and `xtask` are not shipped.

### Module: domain

Takes values that the other crates observed and decides from them alone: which concerns a store raises, and how
answers and failures read.
It is pure: no I/O, no clock, no environment, no dependencies.

Details: [crates/domain/README.md](crates/domain/README.md)

### Module: store

Creates, finds and opens the SQLite file `.hypha/store.db` of a project and reports how it runs.
It is the only shipped crate that touches the disk.

Details: [crates/store/README.md](crates/store/README.md)

### Module: app

Runs the use cases over a `Setting` of values: observe with `store`, decide with `domain`, answer.
Its table `VERBS` is the one list of what Hypha can do; the command line, the MCP tools and the table of commands
above are held to it by tests.

Details: [crates/app/README.md](crates/app/README.md)

### Module: cli

Turns a command line into an `Invocation` and an outcome into a `Message`.
It prints nothing itself.

Details: [crates/cli/README.md](crates/cli/README.md)

### Module: mcp

Serves the verbs that agents get as MCP tools over stdin and stdout.
One process serves one agent and ends when its client leaves.

Details: [crates/mcp/README.md](crates/mcp/README.md)

### Module: hypha

The binary, and the edge of the program: it reads the arguments and the environment once, passes them down as
values, writes the answer and sets the exit code.

Details: [crates/hypha/README.md](crates/hypha/README.md)

### Module: testkit

Holds what the tests of several crates share.
No shipped code depends on it.

Details: [crates/testkit/README.md](crates/testkit/README.md)

### Module: xtask

Runs the gate, the checks every change must pass: format, lints, the shape of the workspace, and tests that run every
line.

Details: [xtask/README.md](xtask/README.md)

## Development

```
cargo xtask setup
cargo xtask gate
```

`setup` installs the one tool the gate needs beyond the toolchain. A change is done when `gate` passes; CI runs the
same command on Linux, macOS and Windows. [AGENTS.md](AGENTS.md) holds the rules for changes, for agents and people
alike.

## Plan

| Step | Content | Proves |
|---|---|---|
| 0 | The store's tables, the graph's rules, the verbs on the command line, tests with racing processes | The store is safe and the verbs suffice |
| 1 | The verbs as MCP tools, claims that renew themselves, what changed in every answer, hints, a live status | Three agents work in parallel without collisions |
| 2 | Text mirror, pointers to evidence, provenance, retraction, verification, summaries, `review` | Knowledge stays findable and correct as it grows |
| 3 | Web view, helpers for ideas, hooks for harnesses | You stay oriented, and ideas stay diverse |
| 4 | Optional: a server over HTTP, a dispatcher that starts agents, merging stores of several machines | Runs that nobody attends, and several machines |
