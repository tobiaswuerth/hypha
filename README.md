# Hypha

Agents are unreliable: they forget, stop half way, call a task done that is not, and cannot be asked. Hypha keeps the
plan, the evidence and the checks outside them. It holds a project's goals, tasks and knowledge in a local graph, and
its server gives each job to a fresh agent process, in the role the graph calls for, with a brief written from the
graph. It settles the job when the process ends, has a second agent review what the first one found, and runs your
check of a goal itself. You follow and steer it in the browser.

![The view of a project](docs/view.png)

## Install

On Linux and macOS:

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
whatever the distribution. The binary needs nothing installed.

A [release](https://github.com/tobiaswuerth/hypha/releases) also holds the archives themselves, each with the binary,
the license and the licenses of the crates inside it. GitHub keeps a signed record of the workflow run that built
every file, and `gh attestation verify <file> --repo tobiaswuerth/hypha` checks a download against it.

To build from source instead, you need git, [rustup](https://rustup.rs) and a C compiler; `rust-toolchain.toml` names
the toolchain, which rustup fetches on the first build:

```
git clone https://github.com/tobiaswuerth/hypha
cd hypha && cargo install --locked --path crates/hypha
```

## Quick start

1. In your project's folder, run `hypha init`. It creates the store in `.hypha` and writes nothing else: the
   instructions your project gives its agents stay yours.
2. Run `hypha serve` and open the address it prints. It listens on this machine only and wants the token in the
   address, which changes with every start.
3. Add a goal in the view, or on the command line. A goal says what to reach and how to tell that it is reached:

   ```
   hypha add goal "Cut the import time below 2 s" --criterion "a 10k-row import takes under 2 s"
   ```

4. In Setup, pick a template or write the command that starts one agent for one job:

   ```
   <your agent's harness> {brief}
   ```

   The command gets the brief in place of `{brief}`, or the path of a file that holds it in place of `{file}`; a
   command with neither is refused. Prefer `{brief}`: a harness that guards against instructions hidden in files may
   refuse a prompt like "read this file and do what it says". `{model}` takes the model of the run's role,
   `{arguments}` the role's further arguments, and `{mcp}` the path of a file that names Hypha as the run's MCP
   server, for a harness that takes such a file. From the command line, `hypha drive --command "<command>"` sets it.
   The templates come from `templates.txt` in Hypha's home folder (the folder that holds the list of projects). Hypha
   creates it with defaults for some well-known harnesses the first time and never changes it again: it is yours. A
   line `[name]` starts a template, the lines under it are its command, and lines that start with `#` are comments.
   Choosing a template fills the command; other lets you type one.
5. Press Start in the command bar, or run `hypha drive --start`. The goal has no task yet, so the first agent plans
   and adds the steps as tasks; the server goes on from there until nothing is left to start, and then says what
   waits for you.

Several agents share one folder: give them tasks that touch different files until each run gets a folder of its own.

## How it works

### The graph

The store, the SQLite file `.hypha/store.db`, is the one place where state lives, and every process opens it
directly. The graph holds nodes and typed links between them.

| Node | Holds |
|---|---|
| goal | A target, how to tell that it is reached (the criterion), the starting point (the body) and, if you set one, its check |
| task | One step toward a goal, with the criterion that says when it is done |
| finding | What a task found, with refs to the evidence; every finished task leaves one, also "tried, did not work" |
| question | Something an agent cannot decide, to you or to another agent |
| hypothesis, decision, summary | What is believed, what was chosen and why, and a digest of the rest |
| hint | A note from you to one agent or to all of them |

Links say how nodes relate: a task is part of a goal, follows from the findings that led to it, waits on the tasks
that block it, and a finding supports, opposes or supersedes another. The rules:

- Knowledge is never edited or deleted. A correction is a new node that supersedes the old one, and what was derived
  from it is marked for review.
- Done is not verified: someone other than the author, or a test, verifies.
- A goal and a task say how to tell they are reached, with `--criterion`. A task serves a goal and holds one step.
- Every entry is small: a title of one line, a criterion of at most 240 characters, a body of at most 1,200. Longer
  material stays in files that refs point to.

### Roles

Every few seconds the server reads each project that is on and starts `hypha work` for what is missing. The state of
the graph says which role a run gets:

| Role | Runs when | May call |
|---|---|---|
| plan | a goal has no open task or all its tasks are settled, or nothing is ready and there is news (a new goal, question, finding, decision, hint or answer of yours, or a failed check) | `show`, `find`, `add`, `update` |
| work | a task is ready | `show`, `find`, `add`, `conclude` |
| review | a finding of a settled task is not verified yet, and fewer reviews than the policy allows (`reviews`, 2 unless set) left it open | `show`, `find`, `update` |
| tidy | the graph holds at least `tidy_at` items to tidy (5 unless set: duplicate findings, moot tasks, contradictions, nodes marked for review and areas behind their summary), nothing else is due and nothing runs, and the graph changed since the last tidy run; with twice that many items, or an area 20 nodes behind its summary (it falls behind at 10), also while other runs live or tasks are ready, taking one free agent and never beside another tidy run | `show`, `find`, `add`, `update` |

The planner adds at most `tasks` tasks at a time (3 unless set), each as much as one worker carries through in one run, and places each
under what it follows from: the goal, or the findings of other tasks. A worker adds none. A task that does not fit its
run goes back to the planner, who splits it into parts. The planner also checks a goal whose tasks are all settled: it
marks the goal met when its criterion holds, or else names at least three ways that the settled tasks did not try and
adds the most promising as tasks. Your answer to a question is news for it: it turns each answer into tasks, or into a
decision that answers the question. A question to you goes straight to Needs you. The tidier works while nothing else
is due, as the last resort before Hypha rests, or beside other runs when the mess is large: it merges findings of one
area that say the same into one finding that keeps the evidence of all, drops the open tasks of a goal that is met or
dropped, settles the nodes that current nodes both support and oppose, clears or settles the nodes marked for review,
and writes the summary of an area that is behind it. Each change goes through the usual commands, so the ledger keeps it and it can be
undone.

A run may call only its role's actions: its MCP server lists no other tool, and the command line refuses the others,
as it refuses every command that is yours alone, so that an agent cannot change the scheduler it runs under.

A role is what its agent is told, the model it takes, further arguments for its command, the actions it may call and
the minutes a run has. The Roles panel of the view shows the roles and edits them. An edited role is the file
`.hypha/roles/<name>.md` in the project, with lines `model:`, `arguments:`, `actions:` and `minutes:`, a line `---`
and the prompt below it; Reset removes the file.

### Policy

The limits and intervals that the scheduler and the roles keep are the project's policy. Each project starts with the
defaults below and changes them with `hypha policy --set <key>=<value>`, as many keys in one call as you like;
`hypha policy --reset <key>` returns one to its default, and `hypha policy` alone lists every key with its value,
default, unit and bounds. The view answers the same list with each look, and sets values through the same command. A
project keeps only the values that differ from the default, in its store, and every run, the scheduler and the view
read the policy anew, so a change holds from the next run on. A value outside its bounds is refused with the bounds,
and a call with one bad item changes nothing.

| Key | Default | Bounds | Meaning |
|---|---|---|---|
| `reviews` | 2 | 0 to 10 | review runs a finding gets before it stays unverified |
| `attempts` | 2 | 1 to 10 | runs of a task that end without a result before it is stuck |
| `silent` | 3 | 1 to 20 | runs in a row that never call Hypha before the scheduler stops |
| `tidy_at` | 5 | 1 to 100 | items to tidy that make a tidy run due |
| `tasks` | 3 | 1 to 10 | tasks one plan run may add |

Six more limits are fixed, shown in the Flow with what they mean, and no setting changes them:

| Limit | Value | Meaning |
|---|---|---|
| `tidied` | 20 | nodes one tidy run may change |
| `summary_after` | 10 | nodes an area gains after its summary before the tidy role writes a new one |
| `idle_seconds` | 86400 | time an open task or an agent may lie untouched before it is called idle |
| `long_seconds` | 7200 | time a claim may be held before it is called long |
| `plan_seconds` | 600 | time a planning round holds the planner's lease |
| `proof_seconds` | 60 | time between two runs of a goal's check |

These six were keys once. A stored value of one of them, or of `obstacles` or `decisions`, is ignored and dropped the
next time the policy is written; `hypha policy --set` of one refuses it and names the keys left, and a playbook that
lists one applies the rest and says it ignored it.

The number of agents, the runs per start and the seconds a check may run are the leash below, set with `hypha drive`.
The prompts of a role may name `{tasks}` and `{tidied}`, which a run's brief fills with the limit's value.

### Playbooks

A playbook is a project's setup without its graph: its policy, its drive settings but the command (the agents at once,
the runs per start, the seconds a check may run and the model) and its edited roles. A setup that worked is worth
using again, so `hypha playbook --export <name>` saves the project's as a playbook (it refuses a name that is taken
unless `--replace` comes with it), `hypha playbook --apply <name>` writes a playbook into a project, and `hypha
playbook` alone lists them. `hypha playbook --default <name>` makes one the default, which `hypha init` applies to a
new project and says so. An applied playbook changes only what it lists, so a playbook of three lines is a patch;
one that is broken is refused, with its line and the fix, before anything is written.

A playbook is a file `playbooks/<name>.txt` in Hypha's home folder (the folder `HYPHA_HOME` names, else
`~/.config/hypha`), beside `projects` and `templates.txt`; the file `playbooks/default` holds the name of the default.
Both belong to you: Hypha writes a playbook only for `--export` and the default only for `--default`, and never
removes either. The format is lines of `key = value` under `[policy]` (the keys of the table above) and `[drive]`
(`agents`, `runs`, `check_seconds` and `model`), and a `[role <name>]` section for each edited role, whose lines are
the lines of its file, each indented by two spaces. Lines that start with `#` are comments.

```
[policy]
reviews = 3
tasks = 5

[drive]
agents = 2
runs = 60
check_seconds = 300

[role work]
  model:
  arguments:
  actions: show, find, add, conclude
  minutes: 10
  ---
  HOW TO WORK
  - Do this one task and nothing beyond it.
```

### The scheduler and its leash

Start lets the server start agents for the project, and Pause stops it from starting more; agents that run finish
their job. Three settings keep it on a leash:

- Agents at once, 1 unless set.
- Runs per start, 30 unless set, so that a loop cannot spend without end. Pausing and starting again counts afresh.
- Minutes per run, 5 unless a role says otherwise. Every answer from Hypha says how much time is left and, once a fifth
  is left, to end now; when the time is up, Hypha ends the command.

`hypha work` runs one job and is what the server calls. It claims the task before the command starts, sets
`HYPHA_AGENT` and `HYPHA_ROLE` for it, keeps what the command writes in `.hypha/runs/<number>.log`, and settles the
job when the command ends: a task the agent concluded or handed back stays as the agent left it, and one it left
without a result goes back open with a checkpoint that says how the run ended. `hypha stop <name>`, or Stop in the
view, ends a run's command within seconds.

When runs go wrong, the scheduler stops rather than spends. A task that a run left unfinished goes to no other worker
until a planning round has seen it. A worker that cannot go on until something else holds hands its task back with
`--blocked "<what must hold first>"`: that becomes a goal the task waits on, under the task's goals, which a planner
plans like any other, and the task is ready again once that goal is met or dropped. A task whose runs ended without a
result as often as `attempts` (2 unless set) is stuck: no worker gets it again until a planning round changes it, by
splitting it into parts, editing its title, body or criterion, changing its status or linking a new blocker, and the
planner's agenda lists it under STUCK with what its runs left. The planner splits it, takes another approach, parks it
as later or drops it, and asks you only when the task needs what only you have. A stuck task that a planning round left
as it was reaches Needs you once, as a task you can open, split or drop. After three runs in a row (`silent`) whose
agent never called Hypha, the scheduler stops starting agents and says what to check.

### Goal checks and review

A goal can carry a check: a command of one line whose exit code tells whether the goal is reached, such as the
project's tests. You set it with `--check "<command>"` when you add the goal, or with `hypha update <goal>`; agents
can neither set it nor mark a goal with a check met. While the project is on, the server runs the check of every open
goal in the project's folder, first when it is set and again once the graph has changed and a minute has passed. Exit
code 0 marks the goal met. Otherwise the planner reads what the check said, and a check that failed after the last
planning round starts the next one. The check runs without a shell, so a script runs through its interpreter, as in
`bash check.sh`, and has 120 seconds, or what `hypha drive --check-seconds` sets, at most 3600; then the server ends it
and every process it started.

Findings are reviewed. A reviewer verifies or retracts each finding of a settled task, and a finding goes back to a
reviewer until the reviews the policy allows (`reviews`) left it open. Then it stays as it is, unverified: the
knowledge list marks it, and while the project is driven it is not asked of you, since nothing waits for it. A node
marked for review, because a finding or decision it rests on was superseded or retracted, is an item of the tidy role
while the project is driven: the tidier reads what changed and clears the mark, changes the node, or retracts or drops
it. A mark it could not settle is not asked of you either while the project is driven.

### What needs you

The server asks you only for what no agent can settle: a question addressed to you and a task that stays stuck after its runs
and a planning round; in a project nobody drives, also the findings to verify and the nodes marked for review. The view lists these in Needs you with a form to answer, and
`hypha status` and `hypha orient` say the same on the command line. Answer a question by adding the answer linked to
it, and tell agents what to look at with `hypha hint`.

A question to you reaches Needs you at once, driven or not, and so does a question to all while a project is on. Answer
it with a few words: the planner takes your answer up in its next round and turns it into tasks or a decision, so you
never type commands.

### Agents you drive yourself

An agent in a session of its own reaches the graph through MCP. Register Hypha as an MCP server over stdio in its
harness: command `hypha`, arguments `mcp`, and the agent's name in `HYPHA_AGENT`, a name of its own for each agent.
Have the harness start it in the project's folder, and check that `hypha orient` names the agent under `YOU`. The
agent claims with `hypha next --claim`, saves where a task stands with `hypha checkpoint` and finishes with
`hypha conclude`, also when the task did not work.

On the command line, `HYPHA_AGENT` names the caller as well: an agent that works through a terminal sets it there,
and you set `HYPHA_AGENT=human` to claim a task yourself. Such an agent works beside the runs of the server.

## The view

`hypha serve` serves the view of every project you opened. It is one page that never scrolls as a whole: a command bar
on top and, below it, panels that tile the window, which you arrange yourself.

- The command bar on top stays where it is: the projects, with a plus to open or create one, the scheduler's state, its
  agents at once, its runs spent, Start and Pause, Save as default and Reset layout for the arrangement of panels, and
  Stop for the server.
- The panels: Needs you, Goals and Agents (each with the time of its run as a bar, Stop and Trace), the Map (the goal
  from its start at the top to its target at the bottom, with each task below what it follows from; drag a node, pan and
  zoom, click a node to read it, press Tidy to lay it out again), the Flow beside it (the scheduler as a chart of its
  states, roles, actions and effects, with every limit and interval on its node or edge as a chip you click to change,
  the runs, live agents and endings of each role, who followed whom, and the playbooks to export, apply or make the
  default for new projects), Knowledge by kind, Runs with how each ended, Activity
  with every change as it happens, the Scheduler, the Roles, the Node you opened, and the Traces (a Trace opens as a pane
  with one line for each thing an agent said, called or got back, which opens on click).
- Drag a panel by its tab: onto the middle of another area to join its tabs, onto an edge of it to dock beside it, above
  or below it, or onto an edge of the window to dock across all of it. An area left empty goes. Drag the bar between two
  areas to resize them, or focus it and press the arrow keys (Shift for a bigger step). A button beside the tabs folds an
  area to its heading.
- A project keeps its layout in `.hypha/layout.json`. Save as default stores the layout you see in `layout.json` in
  Hypha's home folder, beside `templates.txt`, for every project that has none of its own, new ones included, and Reset
  layout drops the project's own file so that it follows the default again. A layout that is broken falls back to the
  default with a message.

## Reference

### Commands

| Command | Answers | For |
|---|---|---|
| `hypha init` | Create the project's store in the current folder, with the default playbook's setup when there is one | you |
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
| `hypha policy` | Show or change the limits and intervals that this project's scheduler and roles keep | you |
| `hypha playbook` | List the playbooks, save this project's setup as one, apply one to it, or make one the default for new projects | you |
| `hypha stop` | End the command of an agent that hypha work started | you |

`hypha serve` prints its address, such as `http://127.0.0.1:53124/#<token>`. It answers no address but `127.0.0.1` and
`localhost`. `--port` picks the port, 0, the default, a free one; `--every` says how many seconds lie between two looks
at the projects, 3 unless given. The server keeps no state of its own, so it can stop and start at any moment; it keeps
the list of your projects in `~/.config/hypha/projects`, a folder to a line, or in the folder that `HYPHA_HOME` names;
the command templates of Setup are in `templates.txt` beside it.

`hypha work` runs one job for a fresh agent, as [Roles](#roles) says. `hypha mcp` serves the agents' commands as tools
over stdin and stdout, with a schema built from each command's parameters; every agent's harness starts its own, and it
renews the agent's claims every 5 minutes while it runs. `hypha <command> --help` lists a command's parameters.

The environment variable `HYPHA_AGENT` names the agent, and `HYPHA_ROLE`, which `hypha work` sets, limits the tools to
the role's actions. Without a name a command acts as the human, and the MCP server acts under a nickname such as
`amber-fox-7k2q`; `hypha next --claim`, `hypha checkpoint` and `hypha conclude` on the command line need the name.

A claim lasts an hour from the command line and 15 minutes through MCP, renewed by every call and the heartbeat, and
5 minutes of grace follow before another agent may take the task. Each claim and takeover raises the task's fence. The
human takes over any claim; an agent takes over one that went an hour without a checkpoint.

Every answer to an agent carries `SINCE YOUR LAST CALL`: what others changed since its last call, and the hints sent
to it. On the command line this needs `HYPHA_AGENT`; `init` and `hint` answer without it.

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

## Design

Hypha holds state and structure, and it runs the agents. It does no reasoning and calls no model: it starts your
agent's harness as a command. Whatever happens inside one run is the harness's business; whatever connects runs is
Hypha's.

| Hypha holds | Something else holds |
|---|---|
| Tasks, claims, findings, hypotheses, decisions and summaries, with their links and their history | Code, raw output and long documents: git and files |
| Conclusions, with pointers to the evidence | The evidence itself, and search in it: files and a search tool |
| What a project knows, shared by its agents | What one agent knows about you: the harness's own memory |
| Which job runs next, who works on what, and how each run ended | The run itself, its context, tools and model: the agent's harness |

Every process opens the store directly, and nothing that drives the work keeps state of its own, so it can stop and
start at any moment:

| What has to hold | How |
|---|---|
| The graph stays consistent | The same library in every process, in database transactions |
| No two agents get the same work | A claim is one atomic write; it expires unless its process renews it |
| The next job is the right one | The role and the job are computed from the graph, and you steer |
| A dead agent blocks nothing | Its claims run out, and its run stops beating |
| An agent knows what it needs | Its brief is written from the graph and its role when its run starts |
| An agent stays in its role | A run may call only its role's actions, as tools and on the command line alike |

Two conditions follow: the store lies on a local disk, and all agents run on one machine in the same operating system.
Out of scope at first: agents on several machines and a store on a network share.

[research.md](research.md) lists the papers behind these decisions, and what each one decided;
[CHANGELOG.md](CHANGELOG.md) lists what changed for users.

### Plan

| Step | Content | Proves |
|---|---|---|
| 0 | The store's tables, the graph's rules, the verbs on the command line, the view, tests with racing processes | The store is safe and the verbs suffice |
| 1 | Runs: a fresh agent process for each job, with a brief from the graph and a role for its kind, settled when it ends | No agent has to keep the books |
| 2 | The server: a scheduler beside the view that starts the runs in roles, a review by a second agent for every result, a worktree for each run, the project's own check, the merge | A goal's tasks get done and verified with nobody typing |
| 3 | Your acceptance of a goal, and its check as a job of its own | A goal goes from one sentence to met |
| 4 | Cycles: a record of every run, digests, new approaches when a goal stalls, tidying, a retrospective | The project learns from its own runs |
| 5 | Optional: agents on several machines, merging their stores | Several machines |

Steps 0 and 1 are done, and of step 2 the scheduler, the roles, the review, the project's check and the view. Not yet:
a folder of its own for each run, the merge, your acceptance of a goal, a text mirror of the graph, export and import,
and keeping a retried call from acting twice.

## Development

```
cargo xtask setup
cargo xtask gate
```

`setup` installs what the gate needs beyond the toolchain: cargo-llvm-cov, and the page's tools of
`package-lock.json` with npm, which needs [Node.js](https://nodejs.org) 24 or later. `gate` runs five sessions and
stops at the first that fails: `files`, `fmt`, `shape`, `lint` and `test`. A change is done when `gate` passes.
[AGENTS.md](AGENTS.md) holds the rules for changes, for agents and people alike, and describes each session.

The shipped crates are layers: each uses only crates above it in this list, and `Cargo.toml` says which, row by row.

| Crate | Does | Details |
|---|---|---|
| `domain` | Decides from values: which tasks are ready, which role a run gets, how answers and failures read. Pure | [crates/domain/README.md](crates/domain/README.md) |
| `store` | Opens the SQLite file of a project, migrates it, and reads and writes the graph. Decides nothing | [crates/store/README.md](crates/store/README.md) |
| `app` | Runs the use cases of `VERBS`, the one list of what Hypha can do | [crates/app/README.md](crates/app/README.md) |
| `cli` | Turns a command line into an invocation and an outcome into a message | [crates/cli/README.md](crates/cli/README.md) |
| `mcp` | Serves the agents' verbs as MCP tools over stdin and stdout | [crates/mcp/README.md](crates/mcp/README.md) |
| `web` | Serves the view over HTTP on `127.0.0.1`; the only crate that opens the network | [crates/web/README.md](crates/web/README.md) |
| `hypha` | The binary: reads the arguments, environment and clock, writes the answer, starts the agents' commands | [crates/hypha/README.md](crates/hypha/README.md) |
| `testkit`, `xtask` | What the tests share, and the gate. Not shipped | [crates/testkit/README.md](crates/testkit/README.md), [xtask/README.md](xtask/README.md) |

On GitHub:

- CI runs on every pull request and every push to main: the job `gate` runs `cargo xtask gate` on Linux, macOS and
  Windows, the job `workflows` checks the workflows with actionlint and zizmor, the job `licenses` holds every crate
  of `Cargo.lock` to crates.io and to the licenses of `deny.toml` with cargo-deny, and `gates`, the one required
  check, passes when all three do.
- Release, started by hand on main, publishes the version `Cargo.toml` names. It builds Hypha for the five targets,
  runs each binary and installs each archive with its install script, and then publishes the archives with their
  checksums, a signed record of the build and the notes of that version's section in `CHANGELOG.md`: every target or
  none.
- Audit runs every Monday and on demand: cargo-audit checks the crates of `Cargo.lock`, and npm the page's tools of
  `package-lock.json`, against the known advisories.
- Dependabot opens a pull request once a month for the minor and patch updates of the crates, the page's tools and
  the actions.

## License

[MIT](LICENSE)
