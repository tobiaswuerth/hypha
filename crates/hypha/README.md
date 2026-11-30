# hypha

The binary and the edge: reads the arguments and the environment, runs a verb or the MCP server, writes the answer and
sets the exit code.

## Inputs & outputs

- In: the arguments; the working folder; `HYPHA_AGENT`; `OneDrive`, `OneDriveCommercial` and `OneDriveConsumer`.
- Out: the answer on stdout with exit code 0, or the error on stderr with exit code 1.

## Core functionality

- Reads the environment once into a `Setting` and passes it down.
- Runs a verb (`hypha init`, `hypha orient`) or serves MCP (`hypha mcp`), as `cli` read the arguments.
- Takes an empty `HYPHA_AGENT` as no name.
- Takes the three OneDrive variables as the synced folders.

## Notes

- The only shipped crate that may read the environment, a clock or a stream, or set the exit code.
- Its tests run the built binary, as a command and as an MCP server.
