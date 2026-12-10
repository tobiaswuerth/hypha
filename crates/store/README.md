# store

Creates, finds and opens a project's SQLite store, and reads and writes the graph inside one transaction at a time.

## Inputs & outputs

- In: a project's folder (`create`), any folder in or below a project or its git worktrees (`find`), a `Site` and a
  closure over a `Ledger` (`write`, `read`), and domain values to write: `Node`, `Link`, `Change`, `Checkpoint`,
  `Agent`, `Lease`, a `Grab` for a claim, a `Filter` for a list.
- Out: the file `.hypha/store.db` and `.hypha/.gitignore`, and a project's text files written whole; a `Site`
  (project folder, store path, journal mode); domain values read back; the failures `exists`, `missing`, `refused`
  and `storage`.

## Core functionality

- `create` refuses a folder that does not exist (`missing`: `no folder <folder>: create it, or check the path`), a
  folder in or below a git worktree, whose `.git` file names the main checkout (`run hypha init
  in <main checkout>`), a folder below a project, as `find` would see it from there, and a folder that holds a store
  already, each naming the folder to use; it writes `.hypha/.gitignore` with `*`, creates the database in journal mode
  `wal` and migrates it. Of two concurrent creations, one wins and the other gets `exists`. When writing
  `.gitignore` or setting `wal` fails, it removes the new store again, so that `init` can run once more.
- `find` walks up from a folder. At a git worktree it uses the store of the main checkout when that has one (domain
  `main_checkout`); otherwise the first folder that holds `.hypha/store.db` is the project.
- `keep_brief` writes the brief of a run to `.hypha/briefs/<name>.md`, creating the folder: it writes a sibling
  staged file and renames it over the file, so that a reader never sees half of it (`put`, below). `drop_brief` removes the
  file. It belongs to the run of that name: `hypha work` writes it before its command starts and removes it when the
  job is settled. A run that died leaves it, and the next run of the name replaces it. `keep_tools` writes the
  harness's tools file `<name>.json` beside it, and `drop_brief` removes both.
- `role_file`, `keep_role` and `drop_role` read, write and remove `.hypha/roles/<name>.md`, the file of a role
  (`None` while there is none). It belongs to the human or the view that edits the role and is never removed by a run.
- `open_trace` creates `.hypha/runs/<job>.log`, where the command of a job writes its output (`Trace` holds the path
  and the file; `twin` clones the handle, so that stdout and stderr share it), and removes the trace of the job
  `MOST_TRACES` (200) before it. `read_trace` reads a trace from a byte offset in chunks of at most `MOST_TRACE_BYTES`
  (65,536), cut at the last line end unless the chunk is the last, and otherwise never inside a character: the bytes
  of one the command has not finished writing wait for the next read. `Traced` carries the text, the next offset and
  whether more follows. A job without a trace reads as an empty one.
- `open_proof_log` creates `.hypha/checks/<goal>.log` anew, where a goal's check writes its output each time it runs,
  and `read_proof_log` reads its last `MOST_PROOF_BYTES` (8,192), from the first whole character on (empty while
  there is none). The file belongs to the scheduler, which writes it over at every run of the check.
- `templates_file` reads `templates.txt`, the user's file of command templates, beside the registry file, and gives
  empty text while there is none, and a message that names the file and says it must be a readable UTF-8 text file when
  it cannot be read: Hypha never creates, rewrites or removes it, the user writes it by hand.
  `DEFAULT_TEMPLATES` is the data file `src/templates.txt` with the built-in templates of well-known harnesses, the
  only file of the repository that names any; each new release may add some. Domain `templates` parses both.
- `default_drive` and `keep_default_drive` read and write your default scheduler setup, `drive.txt` in Hypha's home,
  written whole through a sibling file; an empty home has none and keeps none (`missing`, with the fix). It belongs to
  the user, and Hypha writes it only when asked to save the default.
- `playbook_names`, `playbook_file`, `playbook_exists`, `keep_playbook`, `default_playbook` and `set_default` keep
  the playbooks in the `playbooks` folder of Hypha's home (the folder beside the registry file): `<name>.txt` for each,
  written whole through a sibling file, and `default`, which holds the name of the default. They belong to the user,
  who may edit or remove them by hand: Hypha writes a playbook when asked to export one and the default when asked to
  set it, and never removes either. A name that is no plain word (domain `named`) is refused before it reaches a path,
  an empty home keeps none (`missing`, with the fix, but a list of an empty home is empty), and a list leaves out
  what is no `<word>.txt` file.
- `project_arrangement`, `keep_project_arrangement` and `drop_project_arrangement` read, write and remove
  `.hypha/layout.json`, the layout of the view's panels for one project (`None` while there is none), and
  `default_arrangement` and `keep_default_arrangement` read and write `layout.json` beside the registry file, creating
  its folder, the layout of every project that has none of its own (`None` until one is saved; a read creates
  nothing). Each write goes through a sibling staged file that is renamed over the file (`put`, below). The text is the
  page's, kept whole: the store neither reads nor checks it (`web` does). The project's file belongs to the human who
  arranges the view and lives until they reset it or delete the project; the default belongs to the user, who saves
  it from the view and may edit or delete it by hand. Hypha never removes it.
- `known`, `enlist` and `delist` read and change a registry: a text file with one project folder per line, written
  whole through a sibling file. A folder that resolves to one already listed, spelled another way, is not listed
  again. It belongs to the one that serves several projects and holds nothing about their
  content.
- Opening sets a busy timeout of `BUSY_MILLISECONDS` (5,000), `synchronous=NORMAL` and `foreign_keys=ON`, reads the
  journal mode without setting it, and reads `PRAGMA user_version`, which counts the steps of `LAYOUT` applied. Only
  when steps are missing does it take `BEGIN IMMEDIATE`, read the count again and apply them, so that opening a
  current store writes nothing. A store with more steps than this binary knows is refused (`upgrade hypha`). A test
  holds each step to its copy in `tests/layouts`, byte for byte: a released step is never edited, and what the store
  needs next is a new step with its copy there.
- SQLite is built with `SQLITE_ENABLE_SETLK_TIMEOUT` (`.cargo/config.toml`), so that on Windows a call waiting for the
  write lock blocks on a lock of the operating system for at most the busy timeout and gets it in turn when it frees.
  Elsewhere SQLite's busy handler polls with sleeps that grow to 100 ms, which lets calls that came later take the lock
  first; under a load that keeps the lock held most of the time, a call can wait out the busy timeout there.
- Opening a store (`find`, `open`) and a call that only reads (`read`, `query_only`) close their connection without a
  checkpoint; a migration that opening writes is folded in by the next call that writes. SQLite's last connection to
  close otherwise takes the store's exclusive lock to fold the write-ahead log into `store.db` and delete it, and a
  reader that opens and closes in a loop would hold that lock most of the time on a slow disk, against WAL's promise
  that readers never block a writer. A call that writes and closes last still folds the log in and deletes it, so the
  log stays bounded and `store.db` holds every write once the last writer has closed; after a read closed last, the log
  (`store.db-wal`, `store.db-shm`) may stay beside it until the next write.
- `LAYOUT` step 1: the tables `node`, `link`, `change` (with `seq`), `checkpoint`, `agent` and `lease`, and the
  full-text index `node_text` over title and body, kept by triggers.
- `LAYOUT` step 2: the table `run`, one row per agent that `hypha work` watches: name, command, start, the time its
  record lasts until (`until`) and whether it was asked to stop. `start_run` takes a name that is free or whose record
  ran out, `beat_run` extends a record and answers its stop flag (`None` once it is gone), `stop_run` sets the flag
  of a live run, `end_run` removes it, `runs` lists the live ones and `lapsed_runs` those whose record ran out before a time.
- `LAYOUT` step 3: the table `job`, one row per run of `hypha work`: its number, the worker's name, the profile, the
  task (empty for a planning run), start and end, how the command ended and what the run yielded. `start_job` adds a
  row and returns its number, `end_job` closes a row that is still open, and `jobs_of` lists the rows of one task,
  oldest first, `jobs_on` the rows of every node a `Filter` keeps, oldest first, `jobs_since` counts the rows started at or after a
  moment, `jobs_from` those started at or after a change seq and after a job number, `jobs_recent` lists the newest rows first,
  `numbered_job` finds one by its number, and `newest_job` gives the highest number (0 before any).
- `LAYOUT` step 4: the table `setting`, a name and a value. `settings` lists them by name, `set` writes one, in
  place when the name is there, and `unset` removes one (nothing happens when the name is not there).
- `LAYOUT` step 5: the column `pid` of `run`, the process id of the run's command, 0 until `hypha work` has started
  it. `attach_run` sets it, `run_pid` reads it for a live run (0 for none), and `start_run` resets it when a run takes
  a name over. Any process that reads the store can find the command of a run by it.
- `LAYOUT` step 6: the table `proof`, a goal's check: the goal, the command, and of its last run the newest change
  then (`seq`), the time it started (`at`, 0 before any), whether it passed and what it said. `set_check` sets a
  goal's command and forgets its last run, `proofs` lists them by goal, `proof` reads one, `begin_proof` records that
  a run started (the newest change and the time, its outcome cleared), and `end_proof` keeps its outcome, unless the
  command changed meanwhile, and says whether it did.
- `LAYOUT` step 7: the columns `ended_seq` and `ended_n` of `job`, the newest change and the newest job when the job
  ended, which `end_job` records itself whatever it is given, 0 while the job is open. Whatever came later has a higher
  seq or number, also within the same second. The step fills them for jobs that ended before it by the clock, counting
  what shares the second of the end as before it.
- `LAYOUT` step 8: the column `started_seq` of `job`, the newest change when the job started, which `start_job`
  records itself whatever it is given. A node made after the start has a higher `created_seq`. The step fills it for
  jobs that started before it by the clock, counting what shares the second of the start as after it.
- `LAYOUT` step 9: the column `overview` of `job`, 1 for a tidy run that was given the summary of the whole project
  to write, else 0. `mark_overview` sets it for a job by its number and `overview_job` gives the highest number of
  such a job (0 before any). The step leaves it 0 for the jobs before it.
- `write` runs its closure in `BEGIN IMMEDIATE` and commits on `Ok`; an `Err` rolls everything back. `read` runs a
  deferred transaction on a connection that cannot write. `Ledger::begun` is the newest change when the transaction
  began: what has a higher seq was written by this call and vanishes with a rollback.
- `Ledger` reads: a node, nodes by `Filter` (kind, status, area and the areas below it, owner, author, recipient, a
  linked node and relation, changed after a seq; newest first), the areas in use, links of a node both ways with the
  node at the other end, links by relation, blockers of a task, every `blocks` link with its blocker, claims of an
  actor, live claims (domain `live`), checkpoints of a task (newest first), changes after a seq, the history of one
  entity, the histories of every node a `Filter` keeps (`histories`, by seq), the newest seq, agents, a lease,
  `integrity`. `statements` counts the statements a `Ledger` has run since it began, so that a test can hold how often
  a use case reads the store, whatever the size of the project.
- `Ledger` writes that return `true` when they wrote a row: `insert_node` (`false` when the id is taken),
  `set_fields`, `set_status` (also frees a claim), `set_review` (only when the flag differs), `insert_link`,
  `delete_link`, `insert_checkpoint`, `register`, `record` and `advance` for agents (`advance` also when it keeps the
  later cursor), `depart` (clears an agent's session while it is still the one given), `take_lease`,
  `release_lease` (ends a lease now and keeps it as the last round) and `drop_lease` (removes it, as if the round
  never was). `append` returns the new seq.
- `claim` is one compare-and-set: it takes a task that is open, or claimed with a lease that ran out, `GRACE_SECONDS`
  included, or any claim when `force` is set, and only when every blocker is settled. It raises the fence and
  returns it, or `None` when the guard refused.
- `renew` sets `lease_until` to the later of the old and the new expiry for the claims of one owner and session, and
  returns how many it renewed; `renew_task` does so for one task the owner holds and returns `true` when it did.
- `mark_review` flags the nodes that derive from a node, transitively and safe against cycles, and the targets of
  its `answers`, `supports` and `opposes`, and returns their ids. It neither flags nor follows the node named as its
  successor.
- `search` quotes each word as a prefix (`"word"*`), wants every word first, best match (`bm25`) first, and falls
  back to any word, flagged `partial`. `similar` finds nodes whose titles share at least half of a title's words
  (without `STOP_WORDS`); `strong` when a node of the same kind has all of them.
- `words` splits a text where FTS5 does: a word is a run of letters, digits and combining marks. A `ü` written as
  `u` and U+0308 stays inside its word, and FTS5 matches that word to `Müller` and `Muller` alike.

## Notes

- The only shipped crate that touches the disk, and the only crate that depends on `rusqlite`, whose feature
  `bundled` compiles SQLite with FTS5 into the binary.
- It decides nothing: `app` reads, asks `domain`, and writes inside one `write`. Version checks, transitions, link
  rules and ids are domain's; `insert_node` stores the `created_seq` it is given.
- Refusals come from reads, never from SQLite errors. Every `rusqlite` error, a foreign key included, becomes code
  `storage` with the store's path; so does a kind, status, relation or operation in a row that this binary does not
  know. A store that stays locked by other calls past the busy timeout answers `<store> stayed busy with other calls
  for 5 s, so this call wrote nothing: try again`; `busy` tells that failure apart from the others.
- Sessions are `u64` in domain and signed integers in SQLite; the bits are kept as they are.
- `put` writes every file the store keeps whole: it stages the text in `<name>.hypha-new-<n>` beside the file, the first
  `n` below `MOST_STAGED` (64) that it creates anew, flushes it to disk, and renames it over the file, so that a reader
  sees the old text or the new one, a crash leaves one of them, and writers of one file at once each stage their own.
  A staged file outlives only a write cut off between its creation and its rename; `put` passes it over, and it may be
  deleted while no Hypha command runs. With every name taken, `put` names the files to delete.
