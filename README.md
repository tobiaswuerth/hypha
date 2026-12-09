# Hypha

Hypha runs AI agents on a project and keeps the plan, the evidence and the checks outside them. A project's goals,
tasks and findings live in a local graph. For each job Hypha starts a fresh agent process in the role the graph calls
for, with a brief written from the graph, and settles the job when the process ends. A second agent reviews what the
first one found, and Hypha runs your check of a goal itself. You follow and steer it all in the browser. It works with
any agent harness that a command line can start, and it calls no model itself.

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

The script checks the download against the release's `SHA256SUMS` and installs one file that needs nothing else:
`~/.local/bin/hypha`, or `%LOCALAPPDATA%\Programs\hypha\hypha.exe`, whose folder it adds to your PATH. Run it again to
update; `HYPHA_VERSION` picks another version and `HYPHA_INSTALL` another folder. Builds exist for Windows on x64,
macOS 11 or later on Apple silicon and Intel, and Linux on x64 and arm64. `gh attestation verify <file> --repo
tobiaswuerth/hypha` checks a download against GitHub's signed record of the build.

From source, with git, [rustup](https://rustup.rs) and a C compiler:

```
git clone https://github.com/tobiaswuerth/hypha
cd hypha && cargo install --locked --path crates/hypha
```

## Quick start

1. In your project's folder, run `hypha init`. It creates the store in `.hypha` and writes nothing outside it.
2. Run `hypha serve` and open the address it prints. It listens on this machine only, and the address carries a token
   that changes with every start.
3. Add a goal in the Goals panel, or on the command line. A goal says what to reach and how to tell that it is reached:

   ```
   hypha add goal "Cut the import time below 2 s" --criterion "a 10k-row import takes under 2 s"
   ```

4. Settings opens by itself while the project has no command (later, press Settings in the bar). Under Scheduler, pick
   a template (Hypha ships ten, for the well-known agents; write more, or replace one by its name, in
   `templates.txt` in Hypha's home folder) or write the command that starts one agent for one job, such as `<your agent's harness> {brief}`, and
   Save. Hypha puts the brief in place of `{brief}`, or the path of a file that holds it in place of `{file}`; a command
   needs one of the two. `{model}` takes the model of the run's role, `{arguments}` the role's further arguments, and
   `{mcp}` the path of a file that names Hypha as the run's MCP server. Save as my default keeps this setup for every
   project you create or open without a command.
5. Press Start in the bar, and set the agents at once beside it. The goal has no task yet, so the first agent plans its
   steps as tasks, and Hypha goes on from there until nothing is left to start; then Needs you says what waits for
   you.

The same steps work without the view: `hypha drive --command "<command>" --start` sets the command and starts.

## How it works

### The graph

The store, the SQLite file `.hypha/store.db`, is the one place where state lives; every process opens it directly.
Its write-ahead log, `store.db-wal` and `store.db-shm` beside it, can hold the latest writes: copy the whole `.hypha`
folder, not `store.db` alone.

| Node | Holds |
|---|---|
| goal | What to reach, how to tell that it is reached (the criterion), where it starts, and, if you set one, its check |
| task | One step toward a goal, with the criterion that says when it is done |
| finding | What a task found, with refs to the evidence; every finished task leaves one, also "tried, did not work" |
| question | What an agent cannot decide, to you or to another agent |
| hypothesis, decision, summary | What is believed, what was chosen and why, and a digest of an area |
| hint | A note from you to one agent or to all |

Links say how nodes relate: a task is part of a goal, follows from the findings that led to it and waits on the tasks
that block it; a finding supports, opposes or supersedes another. A link that would close a cycle of waiting is
refused. Knowledge is never edited or deleted: a correction supersedes the old node, and what rests on it is marked for
review. Done is not verified: someone other than the author verifies. Entries stay small (a title of one line, a
criterion of at most 240 characters, a body of at most 1,200); longer material stays in files that refs point to.

### Roles

Every few seconds `hypha serve` looks at each project that is on and starts `hypha work` for what is due. The state of
the graph picks the role:

| Role | Runs when | May call |
|---|---|---|
| plan | a goal has no open task or all its tasks are settled, or an agent is free beyond the ready tasks and reviews and the last round added work or there is news since it (a new goal, question, finding, decision, hint or answer of yours, a task handed back, a failed check, or a goal whose tasks all settled); after a round that added nothing, findings and verifications are no news | `show`, `find`, `add`, `update` |
| work | a task is ready; with fewer agents or runs left than work is due, before a review | `show`, `find`, `add`, `conclude` |
| review | a finding of a settled task is not verified yet, the task serves an open or later goal or none, and fewer reviews than the policy allows (`reviews`) left it open; each such task gets its own run, at the same time | `show`, `find`, `update` |
| tidy | the graph holds at least `tidy_at` items to tidy (duplicate findings, moot tasks, goals and tasks an agent left outside your goals, contradictions, nodes marked for review, areas behind their summary), an agent is free beyond all other work and the graph changed since the last tidy run; with twice that many, or an area 20 nodes behind its summary, also beside other runs; and before any other run once `overview` runs ran since the last summary of the whole project and since the last run that was to write it | `show`, `find`, `add`, `update` |

The planner adds at most `tasks` tasks a round, or as many as agents work at once, each one run's work. With several
agents it keeps as many tasks that can start across the goals, each on other files or another avenue, where the goals
hold work that stands alone. It checks a goal whose tasks are all settled: it marks the goal met when its criterion
holds, or adds the most promising ways not tried yet. It turns your answers into
tasks or decisions. A worker does one task and leaves at least one finding. A reviewer verifies or retracts findings.
The tidier merges duplicates, drops tasks whose goal is over, settles contradictions and marks, and writes summaries.

With `overview` set, a tidy run writes the summary of the whole project every `overview` runs: a summary without an
area, one line per goal (met or open, what holds and on which verified findings, what is not verified, what is open or
at risk) and one for what waits on you, each line naming the ids of the nodes it rests on, which Hypha checks for
agents, who must give it at least one line and can supersede it only with another summary of the whole project; a
summary you add yourself is free of that check. It starts from the one before and supersedes it. Every brief then names
it with its age and the runs since, as the entry point, and says that the graph holds where the two disagree. A run that
ends without it does not make the next one come sooner: that waits another `overview` runs, and the other items get the
tidy runs meanwhile. It is off unless set, until trials show what it is worth.

Only you set the goals at the top. Every goal and task an agent adds is part of a goal or task you added, through
`--parent`, and of no goal that is met or dropped: Hypha refuses one without, one under a question or finding, and an
unlink that would take a goal or task out from under all of yours. Only you place your own goals and reopen one that is
met or dropped, and no goal is part of itself through others. A worker that hands back with `--blocked` a task whose goal is met or dropped is told to hand
it back without. When Hypha tells an agent that no goal is open, it says that only you set goals and how to ask you for
one. You may still add goals and tasks of your own anywhere. A store written by an earlier version can hold goals and tasks that agents
left outside your goals; the tidier puts each under the goal it serves or drops it.

A run may call only its role's actions: its MCP server lists no other tool, and the command line refuses the others and
every command that is yours alone.

### The leash

Start in the bar lets Hypha start agents for the project, and Pause stops it from starting more; agents that run
finish their job.

- Agents at once: 1 unless set.
- Runs per start: 30 unless set; Pause and Start count afresh.
- Minutes per run: 5 unless the role says otherwise. Every answer tells the agent how much time is left; when it is up,
  Hypha ends the command and every process it started.

`hypha work` claims the task before the command starts, sets `HYPHA_AGENT` and `HYPHA_ROLE` for it, keeps its output in
`.hypha/runs/<number>.log`, and settles the job when the command ends: a task left without a result goes back open with
a checkpoint that says how the run ended. `hypha stop <name>`, or Stop on an agent's card, ends a run within seconds.

When runs go wrong, Hypha stops rather than spends:

- A worker that cannot go on until something else holds hands its task back with `--blocked "<what must hold>"`. That
  becomes a goal the task waits on, planned like any other.
- A task whose runs ended without a result `attempts` times is stuck: no worker gets it until a planning round splits
  it, changes it, parks it or drops it.
- A goal whose tasks are all settled but that is not met, and that a planning round left as it was, gets one more round
  that must act on it: mark it met, add a way not tried yet, park it or drop it.
- After `silent` runs in a row whose agent never called Hypha, the scheduler stops and says what to check. Until a live
  run has called Hypha, it starts no more runs than could still end so, whatever the number of agents. A call that
  Hypha refuses, for the role or for its arguments, counts as a call; a command line that `hypha` rejects before it
  opens the project does not.
- A planning round that added nothing is not repeated on findings alone: it waits for a goal, question, decision, hint
  or answer, a task handed back, a failed check, or a goal whose tasks all settled since.

### Goal checks and review

A goal can carry a check: a command of one line whose exit code 0 means the goal is reached, such as the project's
tests. Only you set it, with `--check "<command>"` on `hypha add` or `hypha update`. While the project is on, Hypha runs
the check of every open goal in the project's folder when it is set and again once the graph changed and a minute
passed. Exit 0 marks the goal met; otherwise the planner reads what the check said. The check runs without a shell (run
a script through its interpreter, as in `bash check.sh`) and for 120 seconds unless `hypha drive --check-seconds` says
otherwise, at most 3600.

Every finding of a settled task goes to a reviewer, until `reviews` review runs left it open; then it stays unverified,
and the knowledge list marks it.

### What needs you

Needs you in the view, and `hypha status` on the command line, list only what no agent can settle: a question to you
(or, while the project is driven, to all), a task that stays stuck after a planning round, and a goal with all its
tasks settled that two planning rounds left unmet. In a project nobody
drives, they also list the findings to verify and the nodes marked for review. Answer a question in a few words; the
planner turns the answer into tasks or a decision. Before a project rests on a question nobody answered, one planning
round decides it itself where work waits on it, unless it needs what only you have (an account, money, a secret, a
preference); you can still answer otherwise. `hypha hint` tells agents what to look at.

When nothing is ready, `HYPHA_AGENT=human hypha next --claim` gives you the planning turn, so that you plan by hand:
no planner starts until you give it back, and the scheduler waits for you and says so. Add the steps, then
`HYPHA_AGENT=human hypha conclude` gives the turn back, and the scheduler plans on from there; a turn you never give back
lapses after 10 minutes.

## The view

`hypha serve` shows every project you opened on one page that never scrolls as a whole. The bar on top holds the
projects (a "+" opens or creates one), the live status, and what you use while agents run: Start or Pause, the agents
at once (−, the number, +; a change applies at once), how many are at work of how many you want and why fewer or more
run, the runs spent of this start, and the scheduler's state, whose last words show on a press. Panels, a menu, hides
and shows panels, and Settings opens a dialog for what you set up once: the Scheduler (template, command, model, runs
per start, the time a goal's check may take, and your default), the Roles (view and edit each role), the Layout (save
as the default, reset to the default or to the built-in one) and the Server (Stop). Below the bar, panels tile the
window:

- Needs you, Goals, Agents (each live run with its time, Stop and Trace), Knowledge, Runs and Activity.
- Map: one graph of the whole project, top down, every task under what it follows from, in the colour of its state;
  each open goal is a frame around its tasks, and a sub-goal a frame inside its parent's. Click a node or a frame to
  open it in the Node tab; click it again, or the map's background, or press Escape, to let it go. Flow, beside it,
  draws the scheduler as a chart whose limits you click to change, and a click on a role opens it in Settings.
- Node, shown while a node is chosen, and Traces (what an agent said, called and got back, line by line).

Drag a tab onto another area to join it, onto an edge to dock beside it, or onto the window's edge to span it; drag the
border between two areas to resize them. Fold an area to its heading, or, beside others, to a narrow strip at its side.
A project keeps its layout in `.hypha/layout.json`; Save as default makes the current layout the one for projects
without their own.

## Agents you drive yourself

An agent in a session of its own reaches the graph through MCP. Register Hypha in its harness as an MCP server over
stdio: command `hypha`, arguments `mcp`, a name of its own in `HYPHA_AGENT`, started in the project's folder. `hypha
orient` then names it under `YOU`. It claims with `hypha next --claim`, saves where it stands with `hypha checkpoint` and
finishes with `hypha conclude`, also when the task did not work; with no task claimed, `hypha conclude` alone gives back
a planning turn that `hypha next --claim` gave it. On the command line, `HYPHA_AGENT` names the caller;
set `HYPHA_AGENT=human` to claim a task yourself. Such agents work beside the runs Hypha starts.

## Configuration

### Policy

`hypha policy` lists a project's limits; `hypha policy --set <key>=<value>` changes them and `--reset <key>` restores a
default. The Flow tab changes them too. A change holds from the next run on.

| Key | Default | Bounds | Meaning |
|---|---|---|---|
| `reviews` | 2 | 0 to 10 | review runs a finding gets before it stays unverified |
| `attempts` | 2 | 1 to 10 | runs of a task that end without a result before it is stuck |
| `silent` | 3 | 1 to 20 | runs in a row that never call Hypha before the scheduler stops |
| `tidy_at` | 5 | 1 to 100 | items to tidy that make a tidy run due |
| `tasks` | 3 | 1 to 10 | tasks one plan run may add, or as many as agents work at once |
| `overview` | 0 | 0 to 1000 | runs after which a tidy run writes the summary of the whole project anew; 0: never |

The other limits are fixed; the Flow shows them with what they mean. Agents at once, runs per start, check seconds
and the model are set with `hypha drive`.

### Roles

The Roles section of Settings edits a role's prompt, model, further arguments, actions and minutes. An edited role is
the file `.hypha/roles/<name>.md`: lines `model:`, `arguments:`, `actions:` and `minutes:`, a line `---`, and the
prompt below. Reset removes the file.

### Playbooks

A playbook carries a project's setup to the next: its policy, its drive settings but the command, and its edited roles.
`hypha playbook --export <name>` saves the project's setup, `--apply <name>` writes one into a project (only what it
lists), `--default <name>` makes `hypha init` apply it to new projects, and `hypha playbook` alone lists them. A
default playbook that is missing or broken never stops `hypha init`: the project is created without it, and Hypha
says what is wrong and that `--apply <name>` takes it up once fixed. A playbook is the file `playbooks/<name>.txt` in Hypha's home folder:

```
[policy]
reviews = 3

[drive]
agents = 2

[role work]
  minutes: 10
  ---
  Do this one task and nothing beyond it.
```

### Your default

Your default scheduler setup is the command, model, agents at once, runs per start and check time you use everywhere,
kept in `drive.txt` in Hypha's home folder. `hypha drive --save-default` (Save as my default) writes it from a
project. `hypha init`, and a project opened in the view, take from it what the project has not set while the project
has no command of its own, after the default playbook; `hypha drive --use-default` (Use my default) writes it over a
project's own. A project without a command cannot be saved as your default, and a `drive.txt` that cannot be read never
stops `hypha init` or the opening of a project: the built-in setup applies, and Hypha says what is wrong with the file. Unlike a playbook, it holds the command, which belongs to your machine, and no policy or roles.

### Files

Hypha's home folder is `HYPHA_HOME`, else `.config/hypha` in your home folder; an empty or blank variable counts as unset, and
without either `hypha serve` asks you to set `HYPHA_HOME` rather than keep its files in the working folder. Hypha
creates a file there once and never changes it again unless you ask.

| File | Holds |
|---|---|
| `projects` | the projects `hypha serve` shows, a folder per line |
| `templates.txt` | yours, never written by Hypha: command templates of the scheduler's settings to add to the built-in ones, `[name]` lines each followed by its command; an entry replaces the built-in one of its name |
| `drive.txt` | your default scheduler setup: `key = value` lines of `command`, `model`, `agents`, `runs` and `check_seconds` |
| `layout.json` | the layout Save as default stored |
| `playbooks/` | the playbooks, and in `default` the name of the default one |
| `.hypha/store.db` | the project's graph, policy and history |
| `.hypha/store.db-wal`, `.hypha/store.db-shm` | SQLite's write-ahead log of the store and its index, part of the store; SQLite deletes them when the last call that writes closes |
| `.hypha/roles/`, `.hypha/layout.json` | the project's edited roles and layout |
| `.hypha/briefs/`, `.hypha/runs/`, `.hypha/checks/` | the brief of each live run, the output of the last 200 runs, the output of each goal's check |

## Commands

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
| `hypha conclude` | Finish my claimed task with its findings or hand it back, or give back my planning turn | agents and you |
| `hypha review` | What in the graph needs checking or fixing? | agents and you |
| `hypha status` | What are the agents doing, and what needs me? | you |
| `hypha hint` | Tell one agent or all of them what to look at | you |
| `hypha drive` | Start or pause this project's agents, and set how many work at once and with which command | you |
| `hypha policy` | Show or change the limits and intervals that this project's scheduler and roles keep | you |
| `hypha playbook` | List the playbooks, save this project's setup as one, apply one to it, or make one the default for new projects | you |
| `hypha stop` | End the command of an agent that hypha work started | you |

Three more run the machinery: `hypha serve` serves the view and the scheduler (`--port`, a free one unless given;
`--every`, the seconds between two looks at the projects, 3 unless given), `hypha work` runs one job, and `hypha mcp`
serves the agents' commands as MCP tools over stdin and stdout. `hypha <command> --help` lists a command's parameters.

`HYPHA_AGENT` names the caller; without it a command acts as the human, and the MCP server under a nickname such as
`amber-fox-7k2q`. A claim lasts an hour from the command line and 15 minutes through MCP, renewed by every call; a run
that `hypha work` started holds its claim until the run ends, plus a minute. Then 5 minutes of grace follow before
another agent may take the task. You can take over any claim; an agent can take over one that went an hour without a
checkpoint. Every answer to an agent ends with `SINCE YOUR LAST CALL`: what others changed
and the hints sent to it.

## Failure codes

A command that fails writes `error: <message> [<code>]` to stderr and exits with 1, or with 2 when a rule refused it
(`refused`), so that a harness tells a refusal apart from a failure; an MCP tool answers with the same text, marked as
an error. The message names the fix, the code the kind of failure.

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

## Limits

The store lies on a local disk, and all agents run on one machine in the same operating system; several agents share
the project's folder, so give them tasks that touch different files. Within version 1 a store written by an earlier
release migrates itself on first use, and the command line, the agents' tools and the view's JSON change only by
additions. Not yet: a folder of its own for each run, merging their work, your acceptance of a goal, and agents on
several machines.

## Development

```
cargo xtask setup
cargo xtask gate
```

`setup` installs what the gate needs beyond the toolchain, including the page's tools, which need
[Node.js](https://nodejs.org) 24 or later. A change is done when `gate` passes. [AGENTS.md](AGENTS.md) holds the rules
for changes, [CHANGELOG.md](CHANGELOG.md) what changed for users, and [research.md](research.md) the papers behind the
design. Each crate's README says what it does:

| Crate | Does |
|---|---|
| [`domain`](crates/domain/README.md) | Decides from values: which tasks are ready, which role a run gets, how answers read |
| [`store`](crates/store/README.md) | Opens, migrates, reads and writes a project's SQLite file; decides nothing |
| [`app`](crates/app/README.md) | Runs the use cases of `VERBS`, the one list of what Hypha can do |
| [`cli`](crates/cli/README.md), [`mcp`](crates/mcp/README.md), [`web`](crates/web/README.md) | The command line, the MCP server and the view over HTTP on `127.0.0.1` |
| [`hypha`](crates/hypha/README.md) | The binary: arguments, environment, clock, streams and the agents' commands |
| [`testkit`](crates/testkit/README.md), [`xtask`](xtask/README.md) | What the tests share, and the gate; not shipped |

## License

[MIT](LICENSE)
