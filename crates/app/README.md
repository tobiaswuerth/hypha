# app

Holds the use cases, and the one table of verbs that the CLI, the MCP server and the root README are held to.

## Inputs & outputs

- In: a `Setting` of values (working folder, agent name, synced folders), read once by the binary.
- Out: a `Briefing` or a `Failure` for each verb.

## Core functionality

- Lists every verb in `VERBS`: its name, its summary, whether agents get it as a tool, and the function that runs it.
- `init` creates the project's store in the setting's folder and briefs on it.
- `orient` finds the project from the setting's folder and briefs on it.
- Builds a briefing by handing what `store` observed to the concerns of `domain`.

## Notes

- Reads no environment, clock or stream: every input is a parameter.
