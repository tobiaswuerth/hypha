# mcp

Serves the agents' verbs as MCP tools over stdin and stdout until the client leaves, and renews the agent's claims
meanwhile.

## Inputs & outputs

- In: a `Setting`, a clock and an entropy source as `fn` pointers; the client's JSON-RPC requests on stdin. The
  setting's role, from `HYPHA_ROLE`, narrows what is served.
- Out: JSON-RPC answers on stdout; the failure `protocol` when the session cannot start or breaks off.

## Core functionality

- At start it draws the session (never 0) and, when `HYPHA_AGENT` is not set, a nickname such as `amber-fox-7k2q`;
  every call of this process acts under them.
- Under a role (`HYPHA_ROLE` set) it serves one agent's run: it looks up the role's actions in the project, fails
  when the name is no role, uses session 0, sends no heartbeat, does not depart, and gives `BRIEFED` as its
  instructions.
- Implements rmcp's `ServerHandler` by hand: it names itself `hypha` with the workspace's version and gives
  `INSTRUCTIONS` as the server's instructions.
- Lists one tool per verb of `VERBS` that agents get, and under a role only those among the role's actions (`offered`,
  `tools`), with the verb's summary and a JSON schema built from its
  parameters: `string`, `integer`, `boolean`, `array` of `string`, `string` with `enum` for a choice, `required`,
  each with its summary as `description`.
- Turns a call's JSON arguments into `Arguments` by JSON type: a string, a whole number, `true` or `false`, an array
  of strings. `null` counts as left out; any other value is one error naming the parameter. `perform` reads a text
  as the number or flag a parameter takes. Each call runs `perform` with the clock's time and a fresh entropy value.
- Answers with the text, or with `error: <message> [<code>]` marked as an error, the delta included unless the
  arguments were refused before the store was opened; an unknown tool, or one outside the role, is such an error naming the tools on offer.
- Outside a role the heartbeat, spawned before serving, renews the agent's claims of this session every `HEARTBEAT_SECONDS` (300),
  the first time at start; it ignores failures, such as a folder without a project yet.
- Runs on a single-threaded `tokio` runtime and returns once stdin closes. Then it clears the agent's recorded
  session (app `depart`; not under a role), so that the next server under the same name is not warned of another process, and hands
  back its planning lease.

## Notes

- The only crate that depends on `rmcp` and `tokio`, and with `hypha` the only one that may use tokio's timers.
- A test of the binary compares the tools it lists with the verbs of `VERBS` that agents get, schemas included.
