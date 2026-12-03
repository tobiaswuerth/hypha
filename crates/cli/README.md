# cli

Translates a command line into an `Invocation`, and a use case's outcome into a `Message`.

## Inputs & outputs

- In: the arguments as strings; the `Result` of a use case.
- Out: an `Invocation` (`Run` a verb with its `Arguments`, serve `Mcp`, `Host` the view and the scheduler as a
  `Hosting` of a port and a pause between looks, `Work` one job of a named agent, with its task and command, or `Say`
  a message); a `Message` (its text, and its `Exit`: answered, failed, or refused by
  one of Hypha's rules, with the exit status 0, 1 or 2).

## Core functionality

- Builds the command with clap's builder from `VERBS`: a subcommand per verb with its summary, `mcp`, `serve` with
  `--port` (a `u16`, 0 unless given, which picks a free port) and `--every` (seconds, at least 1, 3 unless given),
  read into a `Hosting`, and `work <name> [--task <id>] [<command>...]`, whose optional command takes every word
  after the name, hyphens included, best after `--`; without one the project's command is used.
- Each parameter becomes an argument: positional ones in their order, the others as `--<name>`. A `Flag` is a switch,
  a `Number` an `i64` (negative ones pass, for `app` to refuse with the parameter's summary), a `List` an option given
  once per item (no splitting at commas), a `Choice` a value with its possible values.
- Reads the matches into `Arguments`: only what was given, a switch only when set.
- `hypha <verb> --help` lists the parameters with their summaries; a `List`'s ends with `; repeat --<name> for more`.
- Returns help, version and usage errors as a `Message`, where clap would print and exit; fails a command line
  without a subcommand and says the help.
- Renders a `Failure` as `error: <message> [<code>]`, the code after the message's first line. A `refused` failure
  exits `Refused`, so that a harness tells a rule's refusal apart from a failure to run.

## Notes

- Prints and reads nothing: the binary writes the `Message`.
- `parse_with` builds the same command from any table of verbs, which the tests use to reach every form.
- The only crate that depends on `clap`.
