# domain

Decides from values alone: turns what the other crates observed into concerns, and holds the answers and failures
every interface speaks.

## Inputs & outputs

- In: an `Observation` (SQLite's version number, the store's journal mode and path, the synced folders).
- Out: concerns as sentences that name the fix; `Briefing` and `Failure` with the text they are read as.

## Core functionality

- Compares SQLite's version with `LEAST_SQLITE` (3.51.3): older versions can corrupt a store that several processes
  write.
- Compares the journal mode with `JOURNAL` (`wal`), the mode in which several processes can write one store.
- Reports each synced folder the store lies in, whatever the case and the slashes of the two paths.
- Renders a `Briefing` as four parts: project, agent, store, and what needs attention.
- Gives each `Failure` a `Code` (`exists`, `missing`, `storage`, `protocol`), printed after its message.

## Notes

- Pure: no I/O, no clock, no environment and no dependencies, held by `cargo xtask shape`.
