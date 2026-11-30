# store

Creates, finds and opens a project's SQLite store on disk and reports how it runs.

## Inputs & outputs

- In: a project's folder (`create`), or any folder in or below a project (`find`).
- Out: the file `.hypha/store.db` in the project's folder; a `Site` (project folder, store path, journal mode); the
  failures `exists`, `missing` and `storage`.

## Core functionality

- Creates the folder `.hypha` and the database `store.db` in it, and refuses a project that already has its store.
- Finds a project by walking up from a folder to the first one that holds `.hypha/store.db`.
- Opens the database with a busy timeout of `BUSY_MILLISECONDS` (5,000) and asks for the journal mode `wal`.
- Reports the journal mode SQLite answered, which is another one where `wal` is not possible.
- Reports the version of the SQLite that is compiled into the binary (`sqlite`).

## Notes

- The only shipped crate that touches the disk, and the only crate that depends on `rusqlite`, whose feature
  `bundled` compiles SQLite into the binary.
- The store has no tables yet.
