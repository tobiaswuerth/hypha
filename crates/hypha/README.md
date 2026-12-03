# hypha

The binary and the edge: reads the arguments and the environment, owns the clock and the randomness, runs a verb, the
MCP server or the web view, writes the answer and sets the exit code.

## Inputs & outputs

- In: the arguments; the working folder; `HYPHA_AGENT`; the system clock.
- Out: the answer on stdout with exit code 0, or the error on stderr with exit code 2 when one of Hypha's rules
  refused the command, and 1 otherwise.

## Core functionality

- Reads the environment once into a `Setting` and passes it down, with the claim length of the interface:
  `CLI_LEASE_SECONDS` for a command, `MCP_LEASE_SECONDS` for the server.
- Runs a verb through `perform` with a `Call` of the time and one entropy value, or serves MCP (`hypha mcp`) with the
  two functions `now` and `entropy`: the server calls both for every tool call, and `now` for every heartbeat.
- Opens the web view (`hypha web`) in the working folder on the port given, prints its address with
  `hypha web: open <address> in your browser; ...` as soon as it listens, and serves it until the page stops it; the
  view calls `now` for every call and `entropy` for its token and for every project it creates. It reads
  `HYPHA_TERMINAL` and `HYPHA_COMMAND` once into the view's `Launcher` (`launch`): the terminal's words, else
  `OPENER` for this system, the agent's command, else none, this binary's path, and `spawn`, which starts the
  filled-in words in the project's folder without waiting for them.
- Supervises `hypha run <name> -- <command>` through app `supervise` with `Os`, the process it starts with
  `std::process`: the command gets `HYPHA_AGENT` set to the name and this terminal, `Os` polls it, ends and reaps
  it when the run is asked to stop, and sleeps `BEAT_MILLISECONDS` between beats.
- Works one job with `hypha work <name> [--task <id>] -- <command>` through app `work`, with the same `Os` and one
  entropy value.
- Hosts `hypha serve`: it refuses a command without `{brief}` or `{file}`, opens the view as `hypha web` does, and
  with a command gives it a `Pulse` (`fleet`): every `--every` seconds app `cycle` runs with a `Fleet`, which starts
  each worker with `std::process` in the project's folder, keeps its handle, and reaps those that ended.
- `now` is the unix time in seconds; `entropy` hashes the nanoseconds since the epoch with a fresh `RandomState`.
- Takes an empty `HYPHA_AGENT` as no name: a command then acts as the human.

## Notes

- The only shipped crate that may read the environment, a clock or randomness, start a process, or set the exit code. It writes a
  command's answer to stdout or stderr; `mcp` serves MCP over stdin and stdout itself and waits on a tokio timer for
  the heartbeat.
- Its tests run the built binary, as a command, as an MCP server and as the web view, and hold the docs and messages
  to `VERBS`. Five
  agents race for thirty tasks, each call a process of its own, released together by a barrier: every task is
  claimed once with fence 1, and SQLite's integrity check passes. Two agents and the human work through a goal on the
  command line.
