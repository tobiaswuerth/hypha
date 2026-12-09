# app

Holds the use cases and the one table of verbs that the command line, the MCP tools and the root README are built
from or held to.

## Inputs & outputs

- In: a `Call`: the `Setting` the binary read once (folder, agent name, the role of the run the agent is in, the
  interface's claim `lease`, the second its run ends at `run_end`, then Hypha's `home` folder, empty when there is none), the actor,
  whether it is named, its session, `now`, an `entropy` value and the `Arguments`.
- Out: the answer as text, or a `Failure` whose message names the fix; the store's writes.

## Core functionality

- `VERBS` (16 verbs; `verb(name)` finds one) lists every verb: name, summary, whether agents get it as a tool, its `Tail`, its `Opening` (create the
  store or find it), its `Parameter`s and the function that runs it. Each verb lives in `verbs/<name>.rs`.
- A `Parameter` has a name, a summary, a `Form` (`Text`, `Number`, `Flag`, `List`, `Choice`) and may be positional
  or required; `const fn` builders make one: `Parameter::text("id", "...").positional().required()`.
- `perform` refuses `all` as the actor (domain `caller`) and checks the `Arguments` against the parameters (an
  unknown name, a missing required one, a wrong form, a value outside a choice or a negative number is refused with
  code `argument`, naming the parameter and its summary; a text is read as a number, a flag or a one-item list where
  the parameter takes one), opens or creates the store, and runs the verb in one write transaction. Inside a run with a
  role (`Setting.role`), `admitted` first refuses every verb that is not an agent verb or not among the role's
  actions (code `refused`, naming what the run may call); `outside` refuses `serve` and `work` there. A named call
  refused by either check still records the call (the tail's `met`), since it reached Hypha: a run that makes it is
  no silent run.
- `Setting::lease_until(now)` is when a claim or renewal made by the call lapses (domain `leases`): `lease` seconds on, or
  for a call in a run the end of the run and its grace. `work` gives its first call, the beats and the `Process` the end
  of the role's minutes (`start` takes it as `ends`), and `tools_file` carries it to the run's MCP server.
- The tail: after an `Appended` verb, in the verb's write transaction, it renews the actor's claims of this session,
  records the call, computes the delta, moves the actor's cursor to the newest change it read and acknowledges the
  hints it showed. The delta follows the answer under `SINCE YOUR LAST CALL`. An `Inline` verb (`orient`, `status`)
  runs the tail before itself in its transaction and renders the delta itself. A tail that fails takes the verb's
  writes back with it, so an error never hides a call that took effect. After a failed verb the tail runs in a
  transaction of its own, and its delta follows the error's first line; a verb with a `salvage` (`checkpoint`,
  `conclude`) first keeps in that transaction what a refused call can keep. A verb that found the store busy (store
  `busy`) gets no such transaction: its failure comes back as it is, and the call writes nothing.
- The delta: a first call registers the actor; another process acting under the same name within
  `MCP_LEASE_SECONDS` is warned of; active hints to the actor arrive by status, so also those written before its
  first call; then the changes of others since the cursor (domain `render::delta`).
- `Call::new` makes a command-line call: the actor is `HYPHA_AGENT`, else `HUMAN`, in session 0. `in_session` makes
  it a served call: the session, and the nickname as actor when unnamed.
- `init` creates the store and answers with the project, the store and its concerns, and how to put agents to work
  (`SETUP`: `hypha serve` and `hypha drive`). It writes nothing but the store. `INSTRUCTIONS` is what the MCP
  server tells an agent that nobody briefed, the steps of one that drives itself; `BRIEFED` is what it tells one that
  Hypha started for a job.
- ``drive`` keeps the project's settings in the store: how many agents work at once (``--agents``), how many runs one
  start may spend (``--runs``), the ``--command`` that starts an agent for one job (it needs ``{brief}`` or
  ``{file}``), the ``--model`` for ``{model}`` and the ``--check-seconds`` a goal's check may run. ``--start`` needs a command that every role can fill, drops a
  lapsed planning lease and starts the count of runs afresh; ``--pause`` stops further starts; both together are
  refused. ``--use-default`` first writes your default scheduler setup over the project's own, so that what else the
  call sets wins; ``--save-default`` last keeps the project's command, model, agents, runs and check seconds as your
  default (store `keep_default_drive`, domain `defaults`). The answer is the state, the command, the model and what the
  scheduler said last, and a line for each default taken or kept.
- ``policy`` keeps the project's policy (domain ``policy``) in the settings of the store, under ``policy.<key>``, and
  only the keys whose value differs from the default: ``--set key=value`` (a list) changes keys, ``--reset key`` (a
  list) removes them, and a value equal to the default is removed too. Every item is parsed and checked before any is
  written, a key named by both lists is refused, and the answer is the list of every key with its value, default, unit,
  bounds and meaning (domain ``render::policy``). It is not for agents (``agents: false``). Whoever decides with a
  limit reads the policy from the same settings where it reads the drive, once per call, and passes it down:
  ``work`` (the briefs fill ``{tasks}`` and ``{tidied}``), ``assign``, ``states``, ``next`` and the ``survey``
  (``attempts``, for the stuck tasks), ``cycle`` (``Limits`` holds the policy for ``tick``, which gives it to the review, tidy and
  planning checks), ``next`` (the planning round and its ``tasks``), ``add`` (the ``tasks`` of a run),
  ``states`` and the ``Snapshot``, which carries the ``policy`` for the view. The fixed limits of ``domain::limits``
  need no policy: ``proven`` waits ``PROOF_SECONDS``, ``beat`` and ``next`` hold the planner's lease for
  ``PLAN_SECONDS``, and ``status`` and the survey use ``IDLE_SECONDS``.
- ``playbook`` keeps the project's setup as files in the home folder (`Setting.home`, store `playbooks`; domain
  `playbook` is their text): with no argument it lists them and the default, ``--export <name>`` saves the project's
  policy, its agents, runs, check seconds and model (no command) and the files of its edited roles (``captured``; a role
  file the role parser refuses stops it), and refuses a name that exists unless ``--replace`` comes with it; ``--apply
  <name>`` parses the playbook and its roles and checks their actions first, then writes the policy (as ``policy`` does,
  through `store_limit`), the drive settings and the role files it lists, and nothing else; ``--default <name>`` makes
  a playbook that exists the default. The three exclude each other, ``--replace`` wants ``--export``, and the verb is
  not for agents. ``init`` ends by applying the default playbook, when the home has one, in its own transaction, and
  says so; a default that is missing, broken, or names roles with actions no agent has is read and checked before
  anything is written, and `init` takes the project without it and says what is wrong and that `hypha playbook
  --apply <name>` takes it up once fixed. Then `adopted` (module `defaults`) gives the project what your default scheduler setup holds and the project
  has not set, while it has no command, and says what it took; a default that cannot be read is passed over with a
  line that says what is wrong and how to fix it, so that it never stops `init`, and a project with its own command
  never reads it. `adopt` does the same for a project the view opens, `scheduler` reads the default, a broken file
  refused with the fix, and `saved` refuses a project without a command.
- ``flowing`` reads, for the route of the view that draws the flow, one `Flowing` in one read-only transaction: the
  `flow` of domain over the project's policy, drive and roles, with the scheduler's beat the caller gives and the
  fixed intervals (`BEAT_MILLISECONDS`, `MCP_LEASE_SECONDS`), the `history` of the newest `MOST_HISTORY` (1,000) jobs
  with the runs that live, the policy, the drive with the runs spent since its start, and the playbooks of the home
  as `Shelved` (each read, or marked with the problem of its file).
- ``enlist_here`` puts the project of a folder on the list of projects: a folder without a project is passed over,
  and any other failure to open its store is returned, so that ``hypha serve`` names it instead of skipping the project.
- ``offered`` gives the built-in command templates (store ``DEFAULT_TEMPLATES``) beside those of the user's file in
  Hypha's home (store ``templates_file``, empty while there is none), both parsed by domain ``templates``: the user's
  entries first, and an entry of the file replaces a built-in one of the same name (domain ``merged``). A user file that cannot be read
  or is malformed does not hide them: ``Offered`` holds the built-in ones and, in ``problem``, the message with the file,
  its line and the fix.
- ``arranged`` gives the text of a project's own layout of the view (``.hypha/layout.json``) and of the default one
  beside the registry file, each ``None`` while there is none; ``arrange`` and ``unarrange`` write and remove the
  project's, ``arrange_default`` writes the default (store ``project_arrangement`` and the others). The text is kept
  whole: ``web`` checks it, since it alone reads JSON.
- A role is the built-in profile (domain ``profiles``) unless ``.hypha/roles/<name>.md`` exists: ``roles`` lists them,
  ``keep`` writes one (its actions must be agent verbs), ``reset`` removes the file, ``fillable`` checks that the
  command fits every role, and ``filling`` takes the role's model, else the project's.
- ``begin`` records a run under a name an agent may act under, or refuses one that runs; ``beat`` renews the run's
  claims by the setting's lease, extends a planning lease the run holds and answers whether ``stop`` asked for the end;
  ``finish`` removes the record. ``reclaimed`` is for the scheduler: a run whose record lapsed by more than domain
  ``LOST_AFTER_SECONDS`` (60) past its beat is lost (its ``hypha work`` died, the server ended it or the machine slept):
  each claim the name holds is released through ``conclude --release`` with a checkpoint, a planning lease it holds is
  dropped, its unended job ends yielding ``lost`` and its record is removed; the beat of a run that comes back finds no
  record and ends its command; one run is reclaimed in one write transaction (``reclaim`` answers ``None`` when another
  server already did), and a lost job is not counted among the runs spent since the start; and its settling finds the job ended and settles nothing a second time. The binary's ``Process`` starts the command (with the role and a ``Trace`` that
  keeps what it writes), says its process id, is polled, and ends it, and everything it started, when a beat says so
  or when the minutes of its role are up (``watch`` with a ``Watch``: domain ``deadline`` from the job's start).
  A beat that finds the store busy is skipped while the last beat that landed is younger than ``RUN_SECONDS``, the
  life of a run's record, so that one slow moment of the disk does not end a healthy agent; past that the watch fails.
  ``attach`` records that id in the run, once the command has started. The verb ``stop`` sets the flag of a live run.
- Every answer to a caller with a role and a live job (store ``live_job``) ends with domain ``clock``: the time its
  run has left. ``add`` refuses a task past domain ``room`` of the caller's role, counting the tasks it added since its
  job started.
- ``work`` runs one job for ``hypha work``, from an ``Order`` (name, task, command, the binary's path, entropy). It
  refuses a name that cannot name a file, a command without ``{brief}`` or ``{file}``, and a command that a role
  cannot fill, then takes the name as ``begin`` does. In one write transaction it assigns the job: a pending review
  (``review::pending``: a stated finding of a settled task that serves an open or later goal or none, domain
  ``tidy::outlived``, and awaits review, domain ``awaits_review`` over the jobs
  of all its settled tasks and the live runs, given to a reviewer with the first of those tasks) unless the order names a task, the name holds a live claim or a task is ready (``ready::candidates``), so that ready work takes the agents first when they are fewer than what is due, else the verb ``next``: the task given, the
  claim the name holds, the best ready task, or the planning lease, which makes a planning round (it also checks a goal whose tasks are all settled); a tidy run comes before all of them but a named or held task when ``tidy::crowded_wanted`` says the mess is large (twice the policy's ``tidy_at`` items or twice ``limits::SUMMARY_AFTER`` of lag) or the summary of the whole project is due (``overview::project``: as many runs as the policy's ``overview`` started since the current summary without an area and since the last run that was given it, domain ``overview::due``; then its matter holds only that job, and the job is marked as given it, so that a run that ends without the summary makes the next one wait another ``overview`` runs), the graph changed since the last tidy run ended, and no tidy run lives; and when none of that is due, a tidy run if ``tidy::wanted`` says
  so: no tidy run lives, the graph changed since the last tidy run ended and it holds the policy's ``tidy_at`` items to
  tidy (the store's check for similar nodes pairs the findings, domain ``tidy::mess`` decides), the brief's matter being
  domain ``render::tidy::matter``. When the name holds nothing, no command starts and the answer
  says why. Every brief ends its matter with the summary of the whole project when there is one
  (``overview::introduced``: its id, title, age and the runs since, domain ``overview::entry``). It writes the brief and the tools file, fills the command (the order's, else the project's), starts it
  with a trace, watches it and settles the job: a task that its agent ended stays as the agent left it, a task still
  claimed is handed back through ``conclude --release`` with a checkpoint, run in the store and not as a call of the
  agent, so that it neither counts as one nor shows as the agent's last call; a review counts the verified and
  retracted findings of the name; a planning round counts the nodes added and the statuses changed and closes the
  planning lease at the planner's own last change; a tidy run counts the nodes its name retired (domain ``tidies``); The brief and tools files go once the job is settled. Each job is
  kept in the store from its assignment (``start_job``) and closed with how the command ended and what the run yielded
  (``end_job``, domain ``jobs``). Settling a job adds no goal and no question: a task whose runs left no result is
  stuck by what ``Records::stalled`` reads from the jobs, the history and the links of the task (domain ``stuck``), and
  the planner's agenda lists it. Settling a job that was reclaimed meanwhile does nothing (``taken_back``). A run
  whose agent never called Hypha (no call of the name since the job started) yields ``silent``: its task is handed
  back but not counted as tried, and a silent planning round drops its lease so the next run plans again. ``tick``
  counts the silent runs in a row since the start, and domain ``schedule`` stops at the policy's ``silent``.
- ``round`` is one beat of the scheduler of ``hypha serve``: it has the ``Starter`` reap what ended, then ``cycle`` for
  every project of the registry (``known``, ``enlist``, ``delist``), and says each notice once in ``Rounds.last``. ``Rounds.counted`` keeps, for each project, the count of the items to
  tidy with the newest change seq it was made at (``Counted``), which ``cycle`` passes to ``tick``: the duplicate scan
  runs again only when that seq moved, and the count is derived state that the server can rebuild. A
  project whose store is missing is taken off the list; any other failure is only said. ``cycle`` takes the
  time of the binary, reclaims the lost runs (``reclaimed``) also while the project is paused, so that a run that
  died with a killed server frees its tasks and the planning turn ``LOST_AFTER_SECONDS`` after its record lapsed, reads the project's
  ``Drive`` (off means nothing more, but what a reclaim said), runs the checks that are due (``proven``), each of the
  two failing alone: the notice says which failed and why (domain ``failed``) and the ``tick`` is
  taken all the same; then it takes the ``tick`` and for a
  ``Start`` has the ``Starter`` run
  ``hypha work a<N>`` in the project's folder, saying who started and who did not; what it said is kept in the
  settings (``said``, ``said_at``). When nothing is due and nothing runs it says what holds the open goals (``holds``: each task of an open goal that is held, waits, is later or moot, and the planning turn as the scheduler sees it, ``plan::onlooker``, so that a turn the human took by hand is named as one, not as the human's own), so that a scheduler that waits always says for what. ``tick`` reads the live runs, the ready tasks (``candidates`` leaves out a
  moot one, domain ``tidy::moot``: open, and part only of goals that are met or dropped, and a parked one, domain
  ``tidy::parked``: part of a later goal; a later task is no candidate either), the tasks whose findings await a review
  (``review::awaiting_review``, each once, leaving out those a review run holds), whether
  planning is due (``plan::due``: a goal without an open task) or welcome in a free slot (``plan::replannable``: an open
  goal and the turn free), the turn being free (``plan::round``) when no round holds it and domain ``planning::heeded``
  says the last round is worth another: the last round added work, or weighty news came, or, unless the last round
  added nothing, a finding (domain ``fresh``), else only news domain ``stirred`` names; weighty news being a goal's check that failed after the round
  ended, domain ``failed_since``, a circle of waiting with a link newer than the round, domain ``unseen``, an open
  question to the human or to all that no planning round has had yet, domain ``undecided``, or an open goal with all
  its tasks settled (``plan::settling``) that changed after the last round saw the graph or that exactly one planning round left as it was, domain ``owed``, so that one more round, which
  sees it under ``UNMET`` (``plan::unmet``), must act on it; the survey of a driven project gives a goal that two rounds left so to the
  human; with an
  open goal, a circle makes planning due beside busy workers too), the items to tidy and the largest lag of an area
  behind its summary and whether the summary of the whole project is due (``tidy::items``, counted while an agent is free and no tidy run lives), whether a tidy run lives (``tidy::running``), the live runs whose agent has not called Hypha since the run began and the runs since the start, and lets domain
  ``schedule`` decide.
- ``proofs`` holds goals' checks. ``asked`` takes ``--check`` of ``add`` and ``update``: on a goal only, from the
  human only, one line (domain ``command``); the store's ``set_check`` keeps it. ``guarded`` refuses anyone but the
  human marking a goal with a check met. A check runs beside the beats and never holds one up. ``proven`` first takes
  from the ``Starter`` the checks of the project that ended (``proved``, each a ``Checked``: the goal, the command and
  its exit code, none when its time ran out, or why it could not be watched) and records each outcome (domain
  ``outcome``, store ``end_proof``), unless the check's command changed meanwhile. A check that passed marks its goal
  met in a change by domain ``PROVER`` when the goal is still open, and says ``met``; one that failed says ``failed``.
  Then it starts the checks that are due (domain ``due``) of open goals that the ``Starter`` is not running yet
  (``proving``): it records the start (store ``begin_proof``) and hands the ``Starter`` a ``Check``: the words of the
  command (domain ``words``, no shell), the project's folder, the check's log and the ``Drive``'s seconds. A check
  that cannot start fails at once. The planner's agenda shows each goal's check with its last outcome, and a goal
  whose tasks are all settled waits for its check instead of being marked by hand.
- `orient` reads the actor's claims with their last checkpoint (late ones aside) and the nodes derived from them
  since the claim, questions to the actor, active hints, open goals with their tasks, live claims of others with
  their last checkpoint, the ranked ready tasks, the audit for `ATTENTION` and every node for the map, and has domain
  render them. When it hears the delta, it acknowledges the hints to the actor that `HINTS` lists (domain `listed`).
- A task is held by its unsettled blockers and by its unsettled parts (tasks `part_of` it, a later one too): `candidates`, `blocked`
  and `holders_of` read both. A task a run left unfinished (domain `unfinished`, `Records::unfinished`) is no candidate
  until a planning round that started after that run has ended (the store's jobs without a node): the planner's
  agenda lists it under `UNFINISHED` with what the last checkpoint left, and a handed-back task is news that starts a
  planning round. Nor is a task while a work run on it lives (domain `run_of`, over the store's live
  runs): an agent that hands its task back while its command still runs keeps it from others until the run settles.
- `states` names the state of each task once (domain `state`): it reads the tasks, the `blocks` and `part_of` links, the
  goals, the live runs, each open or claimed task's jobs (`run_of`, `Records::unfinished`) and, for findings that are not
  verified, the reviews they had (`awaiting`), and answers a map of task id to `TaskState`. `Records` reads the jobs,
  histories and shaping links of all open and claimed tasks at once, and `awaiting` and `pending` the findings with the
  settled tasks they derive from and those tasks' jobs, so that the statements a claim, a conclusion or an orientation
  runs do not grow with the project (`tests/costs.rs`). `candidates` keeps the tasks
  that are `Ready` (but the actor's own lapsed claim), and `conclude` lists what a conclusion made ready from the same
  map, so that no rule of readiness is written twice. A task in a circle of waiting that an older store holds (domain
  `deadlocks`, read by `waits::cycles`) is `Deadlocked`.
- `next` lists the ranked ready tasks, filtered by area. With `claim` and no area, an open goal with no open task
  (domain `unplanned`) is planned first when the planning turn is free for the actor (`due`), and the answer counts
  the ready tasks that wait. With `claim` it answers with the actor's live claim, or its
  lapsed one of this session, which the tail renews, or ranks and claims the best inside its write transaction (the
  store's guarded compare-and-set, the planning lease released) and answers like `show`. With `task` it claims that
  task, or takes it over as domain `seize` allows: the actor's claim of another session, the human, a stale or a
  lapsed claim; a takeover logs `took over from <owner>`. When the area holds none of the ready tasks, it says how many
  are ready elsewhere and plans nothing. When nothing is ready at all it reads goals, live claims of others with the
  tasks waiting on them, and the planning lease `plan`, which a `claim` takes when domain `turn` allows, and has
  domain `render::agenda` answer. `orient` and `status` show the planning lease when that turn is `Idle`.
- `checkpoint` takes `task` or the actor's one claim, holds the claim to domain `hold` (owner, session or fence),
  writes the checkpoint with the seq of its change row and renews that task's lease alone. `conclude` without `task`
  from an actor that holds the live planning lease (`renew::planning`) gives that turn back as `depart` does
  (`renew::hand_back`) and refuses any other argument (domain `bare`). Else it checks the
  same, then rule 4 and the exclusive modes (domain `ending`, `grounded`), writes the given notes as a checkpoint,
  records new findings (derived from the task, its area, the call's refs) and links cited findings, decisions or
  summaries, and ends the task done or dropped (refused while it has open parts, domain `whole`), or released open
  after a checkpoint or parts added since the claim. A release with `--blocked` (refused otherwise, domain
  `blockable`) adds the goal for what must hold first (domain `obstacles::obstacle`), which blocks the task, derives
  from it and is part of the goals above it (`places::above`), or of the task itself when no goal is above it, and
  says that the task waits on it; it is refused while a goal at or above the task is met or dropped (domain
  `obstacles::served`). It answers with the findings, the tasks now ready (those it
  blocked, and the task it is part of), the hypotheses the task tests and the goals whose tasks are all settled. An
  `add` of a part of the actor's claimed task notes how to hand that task back. A
  refused call of an agent whose claim was taken over keeps its notes as a late checkpoint (`salvage`). Without
  `task`, an agent that holds no claim means the task it lost last (domain `forfeited`).
- `review` and `status` read a `Survey` of every node, the links of five relations, review causes, verifications and
  last checkpoints, which domain `audit` turns into concerns; `status` adds the agents with their live claims (the
  caller only with its own), the planning lease, ready and blocked tasks, questions to the caller and the delivery of
  the caller's hints.
- `add` checks the fields (a goal and a task need a criterion, and the summary of the whole project, a summary
  without an area that an agent adds, names on each line the ids of the nodes it rests on, all of them known:
  ``overview::grounded``, domain ``overview::binds`` and ``overview::sourced``), refuses a goal or task of an agent
  without a `parent` (domain `places::placed`) or whose parent fails domain `places::nested` (`places::chain` reads
  the parent and what it is part of), takes the area from the parent, else from the actor's
  one claimed task, when not given, and `from` from that claim for knowledge (not for a goal, task or hint), checks the
  recipient, refuses a strong similar node (domain `alike`), mints an id (the next attempt while one is taken), writes
  the node with its `add` change, and makes its links: `parent`, `from`, `blocks`, `supersedes`, `link` items, every
  current summary of a new summary's area, and `after` into it. It answers with the node, the links, their effects,
  similar nodes other than those it links to, and warnings, among them a recipient that has not called yet (domain
  `awaited`), as do `hint` and `update --to`, a task that serves no goal, and a task whose title joins steps (domain
  `joined`).
- A link is checked by domain `admit` (and `closing` for `blocks` and `part_of`, over the waiting graph of `waits`; a `part_of` also by domain `places::circular` over every `part_of` link, and for an agent by `places::nested`; a `supersedes` of an agent also by domain `overview::succeeds`), written with a `link` change, and has its
  effects, each with a change row of the node it touches: `supersedes` supersedes the target and marks what derives
  from it for review; `answers` answers an open question; `derived_from` into a superseded or retracted node marks the
  source for review and names the successor. Unlinking keeps `supersedes` and reopens a question with no answer left.
- `update` checks the version for content (domain `versioned`), changes the fields a kind lets change (refs added,
  tags replaced), moves the status as domain `transition` allows (verify by rule 6, retract with a reason and mark
  what derives from it, free a claim as domain `seize` allows and tell its owner, acknowledge a hint only as its
  recipient, domain `acknowledging`), makes and removes links, and clears the review mark. Before an unlink of a
  `part_of` it notes, for the node and every goal or task under it (`places::below`), whether a goal or task of the
  human is above it (`places::anchors`), and after it domain `places::kept` refuses an agent's call that strands one or
  unlinks a goal the human set.
- `show` reads a node with its links, history and checkpoints, and with `provenance` walks `derived_from` down to
  the budgets; `find` searches words or lists by filter and reads each hit's last checkpoint and sources; `hint`
  writes a hint by the caller (the human, unless `HYPHA_AGENT` names someone else) to an agent, all, or the owner of
  the claimed task it is `on`, linked `relates` with label `on`.
- `renew` extends the claims of one actor and session by the setting's lease, for the MCP heartbeat. `depart`
  clears the actor's recorded session when a server ends, so that its next server is not warned of a second
  process, and hands back its planning lease: dropped when domain `abandoned` finds the round empty, so that the next
  agent plans at once, and else released as a finished round. `integrity` runs SQLite's integrity check.
- For the web view, `snapshot` reads a project as a `Snapshot` in one read-only transaction: the project and store,
  the time, the newest seq, every node and link, the agents, the last checkpoint of each claimed task, the newest
  `MOST_CHANGES` (200) changes newest first, the ready tasks as the human would get them, the state of each task (`states`), the blocked tasks with
  their blockers, the human's concerns of the audit, the planning lease, the live runs (each a `Running`: the run and the `minutes` of its job's role, 0 when the run has no job), the newest `MOST_JOBS` (100) jobs, the `Drive` and the runs spent since its start;
  `trace` reads what a job's command wrote from an offset. `processes` lists, for a job that has not ended and whose
  run lives, the process of its command and what that process started, through a function the binary passes in that
  lists every process as `Spawned` values (pid, parent, name, seconds it has run), which a `Census` keeps for
  `CENSUS_SECONDS` (2) so that calls within them list once; `descendants` picks
  those from a list of every process, the root first and the children by pid, leaving out a process that has run
  longer than the one its parent id names, since the system reuses ids (on Windows a service started long ago can
  name as parent an id that the run's command holds now). `detail` answers for a node what `show`
  answers with `provenance`, also without writing. Neither registers a caller nor moves a cursor.

## Notes

- Reads no environment, clock or stream: every input is a value in the `Call`.
- An unnamed command-line call hears no delta and moves no cursor, except a verb only for you (`agents: false`) whose
  tail is not `Without`, such as `status`, which shows the human's. It may not claim, checkpoint or conclude: the
  human claims with `HYPHA_AGENT=human`.
- `CLI_LEASE_SECONDS` (3,600) and `MCP_LEASE_SECONDS` (900) are the claim lengths the binary puts in the `Setting`;
  `MCP` is the command that serves MCP, `SERVE` the one that serves the view and the scheduler, `WORK` the one
  that runs a job.
