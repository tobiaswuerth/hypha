# hypha

The binary and the edge: reads the arguments and the environment, owns the clock and the randomness, runs a verb, the
MCP server, one job or the server of the view and the scheduler, writes the answer and sets the exit code.

## Inputs & outputs

- In: the arguments; the working folder; `HYPHA_AGENT`, `HYPHA_ROLE`, `HYPHA_RUN_END` and `HYPHA_HOME`; the system clock.
- Out: the answer on stdout with exit code 0, or the error on stderr with exit code 2 when one of Hypha's rules
  refused the command, and 1 otherwise.

## Core functionality

- Reads the environment once into a `Setting` and passes it down, with Hypha's home folder (`HYPHA_HOME`, else
  `.config/hypha` of the user's home) and the claim length of the interface:
  `CLI_LEASE_SECONDS` for a command, `MCP_LEASE_SECONDS` for the server.
- Runs a verb through `perform` with a `Call` of the time and one entropy value, or serves MCP (`hypha mcp`) with the
  two functions `now` and `entropy`: the server calls both for every tool call, and `now` for every heartbeat.
- Hosts `hypha serve` in the working folder: it refuses to run inside a run of a role, puts the folder on the list of
  projects when it is a project through app `enlist_here`, and fails with the store's message when that project's
  store cannot be opened, opens the view on the port given, prints its address with
  `hypha serve: open <address> in your browser; ...` as soon as it listens, and serves it until the page stops it; the
  view calls `now` for every call and `entropy` for its token and for every project it creates. Every `--every`
  seconds it gives app `round` a `Fleet` of its own, which starts `hypha work <name>` for each agent the scheduler
  wants, in the project's folder and with `HYPHA_AGENT`, `HYPHA_ROLE` and `HYPHA_RUN_END` removed, and reaps those that ended, and
  prints each notice as `hypha serve: <project>: <notice>`. On Windows each `hypha work` starts with a console of its
  own without a window, so that a serve started without a console opens no window per job, and in a job object that
  is killed when the `Fleet` drops it or the serve dies, so that stopping or killing the serve ends every job it
  started with all their processes. The `Fleet` also runs goals' checks (`proving`): it starts the command in the
  project's folder with its output in the check's log, in a job object on Windows, with a console of its own without
  a window, and in a process group of its own elsewhere, killed when the `Fleet` drops it, and keeps it with its
  project, its goal and the moment its seconds are up. At every beat it looks at the checks of the project asked
  about (`ended`): one whose own process ended is done with that exit code, and what it left running is killed; one
  whose seconds are up is killed with everything it started and answers no exit code; the others go on. `of` names
  the goals of a project whose check still runs.
- Keeps the list of projects in the text file `projects` of the folder `HYPHA_HOME`, else of `.config/hypha` in the
  user's home folder (`USERPROFILE` on Windows, `HOME` elsewhere), an empty or blank variable counting as unset. The file of
  command templates, `templates.txt`, lies beside it, and the `playbooks` folder too. Without a home folder the list
  has no place: `serve` refuses to list a project, and nothing is read or written beside it in the working folder.
- Works one job with `hypha work <name> [--task <id>] [-- <command>]` through app `work` with `Os`, the process it
  starts with `std::process` and `process-wrap`, and one entropy value; without a command the project's own is used.
  The command gets `HYPHA_AGENT` set to the name, `HYPHA_ROLE` to the role of the job and `HYPHA_RUN_END` to the second its minutes end (the tools file of `{tools}` carries all three to `hypha mcp`), its output goes to
  `.hypha/runs/<job number>.log`, `Os` polls it, kills it and every process it started, at once, and reaps them when
  the run is asked to stop, and sleeps `BEAT_MILLISECONDS` between beats. The run ends when the command itself ends,
  and the processes it left behind end with it: `Os` asks the command's own process, not the job object or group,
  which on Windows would wait for every process in it. The command starts in a job object on
  Windows and in a process group of its own elsewhere, and is killed when `Os` drops it, so that a `hypha work` that
  dies takes the processes of its command with it on Windows however it dies, and on Unix when it returns or
  unwinds, not when it is killed with SIGKILL. On Unix `Os` handles SIGINT, SIGTERM and SIGHUP with `ctrlc`: the handler
  marks the run halted and wakes the beat, and the next poll kills the command's group, so that the run ends and is
  settled as any run whose command ended, and Ctrl+C on a `hypha work` or on a `hypha serve` in a terminal, which
  reaches the `hypha work` processes of the serve too, leaves no agent behind. Its process id is recorded in the run once it started. It refuses to run inside a run of a role.
- Lists the processes of a run for the view: `listed` reads every process with `sysinfo`; app shares one reading among the calls of 2 s and picks
  `descendants` of the run from it, and `hypha serve` passes it to the view with `now` and `entropy`.
- `now` is the unix time in seconds; `entropy` hashes the nanoseconds since the epoch with a fresh `RandomState`.
- Takes an empty `HYPHA_AGENT` or `HYPHA_ROLE` as not set: a command then acts as the human, without a role. An empty `HYPHA_RUN_END` is not set; one that is no positive whole number of seconds is refused with the fix.

## Notes

- The only shipped crate that may read the environment, a clock or randomness, start a process, or set the exit code. It writes a
  command's answer to stdout or stderr; `mcp` serves MCP over stdin and stdout itself and waits on a tokio timer for
  the heartbeat.
- Its tests run the built binary, as a command, as an MCP server, as a run of a role and as the server of the view, and hold the docs and messages
  to `VERBS`. Five
  agents race for thirty tasks, each call a process of its own, released together by a barrier: every task is
  claimed once with fence 1, and SQLite's integrity check passes. Two agents and the human work through a goal on the
  command line.
