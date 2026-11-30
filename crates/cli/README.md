# cli

Translates a command line into an `Invocation`, and a use case's outcome into a `Message`.

## Inputs & outputs

- In: the arguments as strings; the `Result` of a use case.
- Out: an `Invocation` (`Run` a verb, `Serve` MCP, or `Say` a message); a `Message` (its text, and whether it failed).

## Core functionality

- Builds one subcommand for each verb of `VERBS`, with the verb's summary as its help, and the subcommand `mcp`.
- Returns help, version and usage errors as a `Message`, where `clap` would print and exit.
- Fails a command line without a subcommand and says the help.
- Renders a `Failure` as `error: <message> [<code>]`.

## Notes

- Prints and reads nothing: the binary writes the `Message`.
- The only crate that depends on `clap`.
