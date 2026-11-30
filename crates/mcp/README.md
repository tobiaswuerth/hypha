# mcp

Serves the agents' verbs as MCP tools over stdin and stdout until the client leaves.

## Inputs & outputs

- In: a `Setting`; the client's JSON-RPC requests on stdin.
- Out: JSON-RPC answers on stdout; the failure `protocol` when the session cannot start or breaks off.

## Core functionality

- Names itself `hypha` with the workspace's version, and tells agents to call `orient` first.
- Offers the tool `orient`, described by the summary of the verb in `VERBS`.
- Answers a call with the briefing as text, or with the failure's text marked as an error.
- Runs on a single-threaded `tokio` runtime and returns once stdin closes.

## Notes

- The only crate that depends on `rmcp` and `tokio`.
- A test of the binary compares the tools it lists with the verbs of `VERBS` that agents get.
