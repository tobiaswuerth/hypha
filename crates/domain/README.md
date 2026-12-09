# domain

Decides from values alone: the graph's kinds, statuses, relations and their rules, ids, readiness and ranking, the
store's health, and how answers and failures read.

## Inputs & outputs

- In: values the other crates observed or were given: `Node`, `Link`, `Claim`, `Checkpoint`, `Change`, `Agent`,
  `Lease`, `Run`, the time `now` and an `entropy` value as numbers, an `Observation` of the store, a worktree's `.git` file.
- Out: decisions (`Ok` or a `Failure` whose message names the fix), ids, ranked `Candidate`s, and text: one line per
  node, headers, durations, cut lists, sections, the delta, the orientation, a shown node, found nodes, the outcome of
  a change and the store's concerns.

## Core functionality

- `kinds`: the eight kinds with name, plural, id prefix, statuses (the first is initial) and whether they block;
  `kind_of` reads one from its name.
- `statuses`: the seventeen statuses; `later` parks a goal or task (neither ready nor settled: `update --status later`
  and back to `open`); `settled` (no longer blocks), `current` (still holds); `status_of` reads a status
  a kind has, `status_among` one of a kind or of all; `TRANSITIONS`, the manual changes `update` may make;
  `transition` refuses the rest and names the verb that does it (`next`, `conclude`, a `supersedes` link, or a new
  node for one no longer current), and tells freeing a claimed task apart; `moved` writes a change of status as
  `active -> acknowledged`.
- `relations`: the nine relations; `admit` holds a new link to its constraints (no self links; `blocks` from a goal,
  task, question or hypothesis into an open task; `answers` into a question; `tests` from a task into a hypothesis;
  `supersedes` between two current findings, decisions or summaries, naming the successor of one already
  superseded); `detach`
  keeps `supersedes`; `item` reads a link written as `<relation>:<id>` or `relates:<id>:<label>`.
- `fields`: `plain` holds every text and list argument of a verb to plain text: it ends each line with a newline alone and
  refuses any other control character than newline and tab, and the characters that turn the writing direction
  (U+202A to U+202E, U+2066 to U+2069), so that nothing an agent writes moves a terminal's cursor, sets its title or
  shows text in another order than it holds. It checks and normalises title (one line by any of the `BREAKS` of Unicode, at least one letter or digit as `worded` says, at most 120 characters), body (at most `MOST_BODY_CHARS`, 1,200),
  criterion (at most `MOST_CRITERION_CHARS`, 240, and needed by goals and tasks), a checkpoint note (at most
  `MOST_NOTE_CHARS`, 500), area (lower-case path), tags, refs and priority (1 to 3, default 2); `joined` names the
  word (`and`, `&`, `+`, `;`) by which a title joins steps; `changeable` says which field a kind lets change (content
  of goals, tasks and questions; a hypothesis's criterion once; bookkeeping always; a summary's area never);
  `hint_text` splits a hint into title (its first line, cut at 120) and body; `recipient` accepts a known name or any
  one word, and `awaited`
  warns of one that has not called yet; `caller` refuses `all` as the actor; `acknowledging` lets only a hint's
  recipient acknowledge it, and nobody a hint to all.
- `rules`: `versioned` wants the version read for a change of title, body or criterion and refuses a stale one, or
  one ahead of the node, with the node as it is (`conflict`); `companions` keeps `--reason` with a status and
  `--test` with `verified`; `verification` lets another agent verify a finding, or its author with a named test
  (rule 6); `retraction` needs a reason; `seize` frees or takes over a claim for its owner, the human, or anyone
  once it lapsed or went `STALE_SECONDS` without a checkpoint, and its refusal says when lease and grace run out;
  `alike` refuses a strong similar node unless
  distinct, drops those that no longer hold (`WITHDRAWN`) and those it is told to skip, and keeps at most
  `MOST_SIMILAR` (3); a summary is never similar, since it replaces the one of its area.
- `work`: rules 2 and 4 for the work verbs. `unnamed` refuses an unnamed command-line claim (`UNNAMED_CLAIM`);
  `claimable` refuses a non-task, a settled task, a later one and one with unsettled blockers, naming them; `chosen` takes the one
  claim when no task is named; `hold` lets the owner write in its own session, or another of its processes with the
  claim's fence, and refuses everyone else; `elsewhere` tells a claim of another served session; `lost` tells an
  agent whose claim another took over or freed since its last claim, which keeps its notes as a late checkpoint,
  and `forfeited` names the task an agent lost last; a retry of the agent that concluded a task hears so;
  `noted` wants one of `NOTES`;
  `ending` (`Done`, `Dropped`, `Released`, never drop and release), `grounded` (a finding or `--nothing`, never
  both), `citable` (a current finding, decision or summary), `resumable` (a release after a checkpoint, or parts
  added, since the claim) and `whole` (no open parts left, for done or dropped) check a conclusion; `finding_title`
  and `no_result_title` hold `--finding` and `--nothing` to one title and say how to fit them, `--finding` and the
  reason of `--nothing` each with a word; `stated` refuses a finding whose title starts with `No result: `, which marks what `--nothing` records and
  what the audits spare; `last_checkpoint` (the
  newest that is not late) and `claimed_since` (the seq of the last claim); `complete` tells a goal whose tasks are
  all settled, and `unplanned` one with no open task (a later task is not open).
- `obstacles`: what a task waits on when it cannot go on. `blockable` lets only a hand-back name what blocks it,
  `obstacle` makes the goal for it from `conclude --blocked` (one line, its criterion the same, its body naming the
  task), `served` refuses it while a goal at or above the task is met or dropped, `wholes` says what it is part of (the goals above the task, else the task itself), and `obstructed` says
  that the task waits on it.
- `overview`: the summary of the whole project, the current summary without an area (`of_project`, `current`). It is
  `due` once as many runs as the policy's `overview` started since the last one (0: never); `binds` says that the
  sources bind an agent's summary of the whole project, not the human's; `cited` lists the node ids a text names and
  `sourced` refuses a body without a line, with a line that names none or one that is no node; `succeeds` lets only
  another summary of the whole project supersede it when an agent links them; `entry` is the line every brief carries
  about it: its id and title, when it was written and how many runs ago, and that the graph holds where the two
  disagree.
- `places`: where a goal or task an agent adds stands. Only the human sets the goals at the top: `anchored` is true
  when a chain (a node and what it is part of) holds a goal or task the human made, and `closed` finds a goal in it that
  is met or dropped (`ended`). `placed` refuses an agent's goal or task that names no parent, with the fix. `nested`
  refuses an agent's `part_of` of a goal the human set, and of a goal or task under what is no goal or task, under a
  chain that is not anchored, or under a closed goal. `kept` refuses an agent's unlink of a goal the human set, or one
  that leaves a goal or task unanchored that was anchored before, and `circular` refuses, for everyone, a `part_of`
  that would make a node part of itself through others. `reopened` refuses an agent's change of the status of a goal
  the human set once it is met or dropped. `loose` lists the goals and tasks an agent made that are part of no goal or task
  (leaving out a goal that is met or dropped): the stores written before this rule hold such nodes, and the tidy role
  places them.
- `stuck`: when a task is stuck. `reshaped` is the newest seq at which the task changed (its title, body or criterion
  edited, its status changed, a part or a blocker linked to it), and `stalled` says, from a `Record` of the task's jobs,
  history, links and the planning rounds, that as many runs as the policy's `attempts` ended without a result since
  then (a run counts only if it began at or after that seq), with the count and whether a planning round that began
  after the last of them has ended (`seen`).
- `leases`: `lease_until` says when a claim or its renewal lapses: `lease` seconds after `now` for a call by hand, the end of the run it is made in and `RUN_GRACE_SECONDS` (60: time for the last beat and the release after the command ended, little enough that a dead run frees its task at once) for a call of a run; `run_end` reads the `HYPHA_RUN_END` the binary was given, refusing what is no positive whole number of seconds with the fix.
- `planning`: the project's planning lease `PLAN` for the `seconds` it is given (`limits::PLAN_SECONDS`, 600). `turn` says whether the caller plans
  (`Plan`: the lease is free, its own, or expired with news), another plans (`Busy`) or nothing new came since the
  last round (`Idle`); `onlooked` is that turn as one sees it who holds no lease, the scheduler: `Busy` while any
  lease lives, `Idle`, or none when the turn is free. `bare` refuses a result given with the `conclude` that ends a
  planning turn, and `GIVEN_BACK` is that `conclude`'s answer; `GIVE_BACK` names the command for a turn the human holds,
  which the brief of `next --claim`, `hypha status` and the scheduler's `planning_hold` say. `fresh` says whether goals, questions, findings, decisions or hints were added since, `stirred` the
  same without findings, and `heeded` whether the changes since the last round are worth another: always after a
  round that added work, after one that added nothing only weighty news or what `stirred` names, else weighty news or
  what is `fresh`; `owed` says that a goal whose tasks are all settled gets a round when it changed after the last round
  saw the graph, and one more when exactly one round left it; `widened` raises the policy's `tasks` to the agents that work at once; `abandoned` says
  that a round's planner recorded nothing since it took the lease; `closed` ends a round at the latest change of its
  planner that came before any change of another actor, so a task handed back while the round ran counts as new, `undecided` says that an open question to the human or to all waits for a planning round that began after it was asked (one round gets to decide it, `heard`), `rounds_since` counts the finished planning rounds that began at or after a change, and `extended` holds a round for another `seconds`. `room` refuses a task beyond `most` (the policy's `tasks`, 3, `widened`) that a role may add
  in one run, and `sourced` a task of a role that plans which names neither what it follows from (`--from`: findings,
  tasks or the goal) nor a task as its parent.
- `audit`: the concerns `review`, `status` and `ATTENTION` show, from a `Survey` of nodes, links, review causes,
  verifications and last checkpoints, each a `Trouble` with a subject and a command: nodes marked for review, findings
  without evidence, findings of done tasks not verified (no `No result` ones; the author is told that another agent
  verifies them, or `--test`), findings verified by their author's test, nodes both supported and opposed by current
  nodes (`contradictions` lists them from nodes and links alone), stale claims of others, live claims held past `limits::LONG_SECONDS` (two hours, `SPLIT`) with the command that
  splits the task into parts, open goals whose tasks are all settled (`work::complete`), to check their criterion
  and set them met, the goals of `Survey::unmet` that planning rounds left unmet with all their tasks settled (`UNMET`, which a driven project asks of the human: no role is left to try), open hypotheses without criterion or test, areas behind their summary (`summaries::overdue`),
  and ready tasks untouched for `limits::IDLE_SECONDS` (a day), and each `waiting::Deadlock` (`DEADLOCK`, first, with
  the command that unlinks its newest link; while the project is driven the human sees it only once `Survey::round`
  ended after it was there, `left_in_place`). For the human (`Survey::human`) a stale claim says
  `hypha update <id> --status open` and an idle task `HYPHA_AGENT=human hypha next --task <id>`. While the project is
  driven (`Survey::driven`), a finding of a done task and a node marked for review stay in the list, but their `Concern`
  has `asking` false: nothing waits for them, so `render::overview` leaves them out of `NEEDS YOU` and the view out of
  Needs you (an agent, or a project nobody drives, sees every `Concern` asking). The troubles a role
  or a rule settles in a driven project (`Trouble::handled`: settled goals, untested hypotheses, areas behind their summary and
  idle tasks; a stale or long claim is not one, since no role splits a hand-driven agent's claim) are not the human's then, so the human sees only what needs
  them.
- `summaries`: `lag` gives an area's newest current summary and how many nodes of the area came after it, for `review`
  and `MAP` alike. `overdue` says an area is behind: `after` (`limits::SUMMARY_AFTER`, 10) nodes past its summary or without one;
  the tidy role writes the summaries of the areas behind.
- `ids`: `mint` makes `<prefix>-<4 characters>` from splitmix64 over entropy, ordinal and attempt, and refuses after
  `MOST_ID_ATTEMPTS` (8); `nickname` makes `<adjective>-<noun>-<4 characters>`.
- `ago`: `span` (`under 1 min`, `4 min`, `3 h`, `2 d`), `since` (`just now`, `4 min ago`), `lease`
  (`12 min left`, `expired 5 min ago`), all clamped at zero.
- `states`: the one state of a task, from values: `state` takes the task and its `Facts` (the blockers and open parts
  it holds on, the work run that holds it, whether its goals ended or are later, whether a run left it unfinished,
  how many of its findings still wait for review) and answers one `TaskState` with its reason. Done is `Review(n)` while
  `n` findings of it wait for review, else `Done`; dropped is `Dropped`; later is `Later`. Of an open or claimed task
  the first that holds wins: a live claim or a work run (`Running(who)`), a later goal (`Later`), goals that ended
  (`Moot`), a circle of waiting (`Deadlocked(ids)`, the others of its circle, see `waiting`), unsettled blockers and
  parts, questions to the human among them (`Waits(ids)`), runs that left no result as often as the attempts since the
  task last changed (`Stuck(runs)`), a run that left it unfinished (`Planning`), else `Ready`; a lapsed claim leaves it
  ready. `TaskState::name` is what the view reads.
- `waiting`: the one graph of what waits on what, from values. A task waits on what blocks it (`Y blocks X`: any
  blocker, a goal included) and a task or goal on its task parts (`Y part_of X` with `Y` a task and `X` a task or goal;
  a goal or question that is part of something makes nothing wait): the link runs from the holder to the waiter.
  `closing` refuses a new `blocks` or `part_of` link that would close a circle in it, counting every link whatever the
  statuses, names the circle (its first and last `STEPS_AT_EACH_END` (3) steps and how many lie between) and the
  command that unlinks its newest link that was stored before this call (`unlinking`; links newer than `kept` are the
  call's own and vanish with the refusal), or else asks to leave one of the call's new links out.
  `deadlocks` finds the circles an older store may hold: only among nodes not settled, by pruning nodes without a way
  in or out and keeping the strongly connected rest, one `Deadlock` for each, with its members and its newest link to
  unlink (`command`). `unseen` says a circle has a link newer than a planning round (news that makes a round due) and
  `left_in_place` that a round ended after it was there.
- `ranking`: `rank` (open before lapsed claims, priority, tasks unblocked, other agents in the area, age in
  hours, creation); `reasons` (`p1 · unblocks 3 · b in area · 2 h old`); `live` and `stale` claims, `GRACE_SECONDS`
  (300).
- `worktrees`: `main_checkout` reads a worktree's `.git` file and returns the main checkout's folder.
- `templates`: the file of command templates the user edits. `templates` reads `[name]` lines with the lines under
  each, joined with spaces, as the command; empty lines and lines that start with `#` are ignored. It refuses a command
  before any name, an empty or unplain name, a name twice, a name without command, a line that starts with `[` but is no `[name]` line and a command with a
  control character (a tab is kept), each with its line and the fix; a lone CR line end is refused as a whole. A leading
  byte order mark is skipped.
  `merged` puts the user's templates first and adds the built-in ones whose name the user's do not take.
- `drive`: how a project is driven. The settings `ON`, `AGENTS`, `RUNS`, `SINCE`, `COMMAND`, `MODEL`, `SAID` and
  `SAID_AT` make a `Drive` (`drive`; a missing or non-numeric one takes the usual: off, 1 agent, 30 runs). `count`
  holds `--agents` and `--runs` to 1 up to a most (`MOST_AGENTS` 16, `MOST_RUNS` 10,000). `words` splits a command at
  blanks, a double quote grouping what it holds, and `fits` holds a command to one line (no `BREAKS`) whose quotes close and to `MOST_COMMAND_CHARS`
  (4,000), with a message that names the limit; `one_line` holds the model to one line, so that a saved default and a
  playbook read back what they wrote. `agent_name` takes 1 to `MOST_NAME_CHARS` (32) letters, digits, `-`
  and `_`, and not `all`, so that a name reaches no shell unquoted; `startable` refuses a drive without a command.
  `CHECK_SECONDS` holds the seconds a goal's check may run, 120 unless set, at most 3,600.
- `limits`: the limits that were keys once and are fixed now, each a `Fixed` (name, value, `Unit`, meaning, and
  `seconds` for the clock): `TIDIED` (20), `SUMMARY_AFTER` (10), `IDLE_SECONDS` (a day), `LONG_SECONDS` (two hours),
  `PLAN_SECONDS` (ten minutes) and `PROOF_SECONDS` (a minute). The flow shows them as fixed bounds.
- `policy`: the limits and intervals of a project's scheduler and roles, one field of `Policy` for each of the six
  `Key`s (`reviews`, `attempts`, `silent`, `tidy_at`, `tasks`, `overview`). `RETIRED` names the keys that were taken out (the six
  limits of `limits`, `obstacles` and `decisions`): `stale` finds them among the settings, which are ignored when read
  and dropped on the next write, and `named` refuses one with the keys left. `USUAL` holds the defaults, which are the limits
  Hypha had before they became settings, and `Policy::default` is `USUAL`. `Key::limit` is the table of one key: its
  name, its meaning in a line, its `Unit` (`count` or `seconds`) and its bounds, which hold its default; `Limit::admits`
  tests a value, `usual` gives the default and `stored` the name a setting keeps it under (`policy.<key>`).
  `Policy::get` and `with` read and set one field by its key. `policy` reads a `Policy` from the settings of a project:
  only keys stored under their prefix count, and a value that is no number or lies outside its bounds reads as the
  default. `assignment` parses a `key=value` and `named` finds a key, each refusing with the fix (the keys, or the
  bounds and unit). `seconds` turns a count of seconds into the `i64` the clock uses, and `numbered` fills `{key}` in a
  text with the policy's values, as the briefs of the roles do for `{tasks}` and `{tidied}`.
- `render::policy`: `listed` writes the sections `POLICY` (a line for each key: its value and unit, its default, its
  bounds and its meaning) and `CHANGE` (how `hypha policy` sets and resets).
- `flow`: the scheduler described from values, as the page draws it. `flow` takes a `Setup` (the policy, the `Drive`,
  the four roles as the project has them and the fixed `Intervals`) and answers a `Flow` of `Station`s (`Part`: `State`,
  `Role`, `Action`, `Effect`, `Rest`; an `id` like `state:held`, `role:work`, `action:add`, `effect:finding`,
  `rest:paused`; a label, detail lines and `limits`) and `Edge`s (`from`, `to`, a label, an `order` and `limits`). The
  states are the occasions of a job in the order `assign` tries them, each called by an edge to the role it gives
  (`order` 1 to 8: a named or held task, a finding to review, a large mess to tidy beside other runs, a goal without an open task or whose tasks are all
  settled, a ready task, news since the last planning round, a mess to tidy, and nothing due), joined by `otherwise` edges; the rest of the edges are the scheduler's gates (paused, stopped,
  every agent busy, waits for you), what each role writes (finding, task, goal, question, decision, status change) and
  what each write feeds. A role node holds its summary, when it runs, its model, how a job of it ends and its minutes;
  an action node is a verb some role may call, so an edited role shows. A `Bound` names a limit that bounds a node or an
  edge, with its `key`, `value`, `unit`, `source` (an `Basis`: `Policy`, `Drive`, `Role`, or `Fixed` for the intervals the
  user cannot edit: the scheduler's beat, the beat of a job, how long a run stays listed, the claim lease), its bounds
  and its meaning; every key of the policy bounds something. The module holds its states, edges and gauges as data
  tables, and a test of `app` holds their order to the one `assign` takes.
- `history`: what happened, from the jobs of the log: per role `RoleStats` (runs, live runs, how the ended ones ended
  as `Finish`s with a count each, the mean and the median seconds of the ended ones) and the directly-follows `Follow`s, over
  the jobs ordered by start: for each role pair the count and the mean gap (the seconds from the end of the earlier job
  to the start of the next, 0 when they overlapped or the earlier lives).
- `defaults`: your default scheduler setup as `Defaults` (command, model, agents, runs, check seconds, each optional),
  read by `parse` from the `key = value` lines of `drive.txt` (a line it cannot hold is refused as `drive.txt line <n>:
  <problem>: <fix>`, a command without `{brief}` or `{file}` too) and written by `written`; `kept` takes it whole from a
  project's `Drive`, `missing` keeps what a project without a command has not set, `assignments` lists the settings to
  write and `describe` says it in one line. A byte order mark at the start is skipped, and a value a message shows
  is cut to 40 characters (`one_line` of `render::lists`).
- `playbook`: a project's setup without its graph as a `Playbook` (the policy keys it lists, the drive settings it
  lists but the command, and role files), read by `parse` from the text of a file `playbooks/<name>.txt` and written
  by `written`. The sections are `[policy]` (`key = value`), `[drive]` (`agents`, `runs`, `check_seconds`, `model`) and
  `[role <name>]` (the lines of the role's file, each indented by two spaces); `#` starts a comment. A refusal says
  `playbook <name> line <n>: <problem>: <fix>` for a line before a section, a section twice or unknown, a key that no
  policy has or a value outside its bounds, a setting twice, a role that is none or has no lines or whose file the role
  parser refuses. `named` takes a name of 1 to 32 letters, digits, `-` and `_`, so that it reaches no other folder;
  `describe` says what a playbook holds in one line. `Shelved` is a playbook of the home as it was read, or its problem.
- `render::playbooks`: `listed` (`PLAYBOOKS` with the default marked and a broken file's problem, `CHANGE`), and the
  answers `exported`, `applied`, `initial` and `defaulted`.
- `proofs`: a goal's check. A `Proof` is the goal, its command, the `seq` of the newest change and the time `at` when
  it last started, whether it passed and what it said. `command` takes one line of at most `MOST_COMMAND_CHARS` (500).
  `started` tells a check that started and has no outcome yet, and `failed_since` whether a check that started at or
  after a moment has failed. `due` runs a check that never ran, or once
  `every` seconds (`limits::PROOF_SECONDS`, 60) passed since it started and the graph changed after it or it has no outcome, as when the serve
  that ran it stopped. `outcome`
  turns an exit code, or none when the time ran out, and the output into passed and `said`: `exit <n>` or
  `ran out of time`, then the last `MOST_SAID_CHARS` (600) characters of the output. `PROVER` (`hypha`) is the actor
  of the change that marks a goal met.
- `render`: `line` (`<id> <kind> <status> <area> "<title>"` and markers such as `[review]` or
  `[claimed by b, 12 min left]`), `header` (with `v<version>` and `p<priority>`), `cut` (`N more: <call>`),
  `section` (a label column of width 9, wider for a longer label), `number` and `tally` (`1 task, 3 findings`),
  `brief` (a text's first line up to 120 characters, ending `… (<call>)` when it leaves something out).
- `render::delta`: what an agent hears since its last call, at most `MOST_DELTA` (8) lines, then
  `... and N more: hypha find --since <seq>`, which counts every line cut. First a first call or another process
  under the same name, then the hints to the agent, a claim taken over (`took_over`) or freed (`freed`), a move, conclusion,
  late checkpoint (`LATE`), review mark, verification, supersession or retraction of a node the agent wrote or holds,
  a question to it, a hint to all; then `+ <counts> by <actors>` and the newest nodes added. `quoted` points to a
  hint's body with `(more: hypha show <id>)`. It says which hints it showed, so that they are acknowledged. `recent`
  renders the section `SINCE YOUR LAST CALL`, `nothing new` when empty.
- `render::orient`: the briefing from an `Orientation`: `PROJECT`, `YOU` (the human on an unnamed command line and how
  an agent names itself; claims with lease, fence, last checkpoint and what was recorded during them; questions to the
  agent), `HINTS`, `GOAL` (with its criterion and how many of its tasks are settled), `SINCE YOUR LAST CALL`,
  `OTHERS`, `READY`, `ATTENTION` (the count of each trouble of the audit, the stale claims by name), `MAP` (areas
  with the areas below them, their summary and how many nodes are newer) and `STORE` with its concerns. `HINTS`,
  `OTHERS`, `ATTENTION` and `MAP` are left out when empty; an empty `GOAL` says how to add one to the human and, to an agent, that only the human
  sets goals and how to ask for one (`agenda::ASK_FOR_GOAL`), an empty `READY` that `next --claim` plans, or while
  planning idles what starts the next round.
  A claim of another process acting as the agent says how to take it over. Each list is cut at its `MOST_*` budget
  and names the call that shows the rest; `MAP` counts the areas it leaves out. A criterion and each checkpoint note
  read as their `brief`. `listed` says which hints to the agent `HINTS` shows, so that they are acknowledged.
- `render::next`: the ready tasks best first (`counted`: 5 unless given, at most `MOST_NEXT` (10)), cut with `rest`
  (`next --count <n>`, past `MOST_NEXT` `NARROW`); an area with none ready and how many are ready elsewhere
  (`outside`); a claim with its fence and whom it was taken from, and the live claims that keep `next --claim` from
  taking a second, those of another process acting as the agent (`parted`) with how to take them over.
- `render::agenda`: the answer when nothing is ready, or when a goal with no open task is planned first while
  `ready` tasks wait: how to add a goal (to an agent, `human` being false, that only the human sets goals, `ASK_FOR_GOAL`), every goal met, goals to check, live claims others hold that tasks wait on,
  who plans, and for the planner first each `DEADLOCK` with the command that breaks it, then its goals with what is known of each (`MOST_KNOWN_CHARS` (600)), the tasks runs left
  unfinished (`Left`, with what the last checkpoint says remains, `MOST_LEFT_CHARS` (200)), open questions, untested
  hypotheses, blocked tasks, live claims, the later tasks and goals (`Later`, under `LATER`, with the goals a task
  serves and `hypha update <id> --status open` to take one up again; with no goal open they are all it lists), how to
  add a task (`MOST_PLANNED` (5) each) and `render::pace::how`: each task as much
  as a worker carries through in the minutes of a run, work that builds on itself in one task, at most `tasks` (the policy's, 3,
  or the `agents` that work at once) at a time, and with several agents as many tasks that can start, each on other
  files or another avenue, where the goals hold work that stands alone; unfinished tasks split into parts; `resting` says what starts the next planning round while it idles, to the human or to an agent.
  A goal with a check shows it under the goal: not run yet, started with no outcome yet, passed, or failed with what
  it said; a goal with a check whose tasks are all settled waits for the check instead of naming
  `hypha update <goal> --status met`.
- `render::proofs`: what is said about checks: `told` (a goal's check and its last outcome), `set`, `met` and
  `failed` (the notices of `hypha serve`), and the refusals `held_back` (an agent marking a goal with a check met),
  `only_human` and `not_a_goal`, each naming the way forward.
- `render::work`: a saved checkpoint with the lease left, and a `Conclusion`: the findings, tasks now ready,
  hypotheses to settle, goals to check (these three at most `MOST_DELTA` (8) each) and findings without evidence.
- `render::review`: the audit's concerns by trouble, each with its total, at most `MOST_REVIEW` (5) and a command;
  `attention` counts them for `orient`.
- `render::overview`: `status` for the human: `AGENTS` (live claims with checkpoint, lease and last call first, then
  agents without a claim, counted past the budget; agents quiet for a day counted), `PLANNING` (who plans, or idle
  until news), `READY`, `BLOCKED`, `NEEDS YOU` (questions to the human and every concern the audit gives the human,
  the same as the view's Needs you), `HINTS` with their delivery and `SINCE YOUR LAST CALL`, at most `MOST_STATUS` (8)
  each.
- `render::show`: a node from a `Shown`: header, area, tags, recipient, author and age, claim with lease and fence,
  criterion (`when`, `done when`, `test`), the cause of a review mark, who verified it, the reason given with the move
  to its status (under the status, such as `retracted`), refs or how to add evidence, body, links out and in by
  relation (`MOST_LINKS` (8) each), the last and late checkpoints with each note in full (`notes`), and
  the provenance from an `Basis` tree under `sources` (`MOST_DEPTH` (6) levels, `MOST_BRANCH` (4) per level,
  repeats marked).
- `render::found`: the nodes `find` matched, one line each with their markers (a claimed task's checkpoint, a finding
  without evidence), the partial or empty result, and the rest past the limit (`MOST_FOUND` (20), at most 100).
- `render::outcomes`: the answer of `add`, `update` and `hint` (`added <header>`, notes, links, effects, similar
  nodes, warnings), and the texts that change rows and answers share: a link, a supersession, review marks with their
  cause (at most `MOST_DELTA` (8) nodes), an answered or reopened question, a freed claim, a new area, no area.
- `render::runs`: the answers about a run that `hypha work` watches: `running`, `busy` (a second run of a name, with how to end the first),
  `asked`, `absent`, `ended` (with the exit code, or by a signal), `stopped` and `out_of_time`; a run's record lasts
  `RUN_SECONDS` (30) past its last beat, and once it lapsed by `LOST_AFTER_SECONDS` (60) more its run counts as lost. `deadline` is when a run's minutes are up, and `clock` the line every answer
  in a run ends with: the minutes left, and once a fifth is left the seconds and to end now.
- `render::drive`: `driven` writes the sections `DRIVE` (off, or on with the agents at once and the runs spent),
  `COMMAND`, `MODEL` and, when there is one, `SAID`.
- `profiles`: what a run is for. A `Profile` has a name, a summary, when it fits, the words for what its agent is
  doing, the heading of its brief, its rules, its endings, the `actions`, the verbs its agent may call, and `adds`,
  whether its run may add tasks (`PLAN` may, up to the policy's `tasks`; the others add none;
  `planning::room` refuses one more); the rules and endings hold `{tasks}` and `{tidied}` where a policy value belongs,
  which `brief` fills from the `Policy` it is given;
  `PROFILES` holds `PLAN` (a goal without an open task or whose tasks are all settled, or news, among it an answer of the human, which it turns into work), `WORK` (one ready task), `REVIEW` (findings not yet verified) and `TIDY` (a graph with items to tidy, marked nodes among them, which adds no task). `RETIRED_ROLES` names the roles that were taken out (`rethink`, `decide`) and `retired_role` says, for the file of one in a project, that it is ignored and how to fix that. `fitting` picks the profile of an `Occasion`, `profile` one by its name. A `Role` is a
  profile with a model, arguments, actions, the minutes of a run (`MINUTES` (5) unless set, 1 to `MOST_MINUTES` (120))
  and a prompt: `usual` makes the one a profile has by default, `role` reads a role file (lines `model:`,
  `arguments:`, `actions:` and `minutes:`, a line `---`, then the prompt; without `---` the whole
  file is the prompt, and any other line above it is refused), `written` writes one back, and `allows` and `barred`
  hold a call to the role's actions. `brief` writes what the agent starts with: who it is, the actions of its role (as
  tools or as commands, whichever its harness offers), the matter under the profile's heading and the role's prompt. `briefed` refuses a command without `{brief}` or `{file}`, and `filled`
  puts the brief, its file, the tools file (`{mcp}`), the model and the arguments into the command's words
  (`{model}` without a model is refused; a word that is exactly `{arguments}` becomes the role's words).
  `tools_file` writes the JSON that points an agent's harness at `hypha mcp`.
- `json`: `quoted` quotes a text as JSON.
- `jobs`: what a run yields (`yields_of` lists, for a role, how a job of it may end). `of_task` reads it from the task once the command ended (`Concluded`, `Dropped`,
  `Returned`, or `Nothing` while the worker still holds it), `of_plan` from the count of nodes a planner added
  (`Planned`, `Unplanned`) and `of_review` from the count of findings a reviewer settled (`Reviewed`, `Unreviewed`) and `of_tidy` from the count of nodes a tidier retired (`Tidied`, `Untidied`), and `of_decision` from whether the question the run took is answered by its end (`Decided`, `Left`). `Lost` is what `hypha serve` writes for a run whose beat lapsed for good: it is no try of its task (not in `FRUITLESS`), no silent run, and `finished` (a job that ended with a result of its role) leaves it out of `reviews` and `decisions`.
  `judges` tells the operations (`verify`, `retract`) that settle a finding. `ending` keeps how the command ended,
  cut at `MOST_ENDING_CHARS` (400). `FRUITLESS` names the yields that left a task open (left without a result, or handed back), and `told` picks the checkpoints of the last `attempts` such runs.
  `unfinished` is true while a task's last ended run left it open, no part has been added since that run ended (a
  `created_seq` above the run's `ended_seq`), and no planning round that started after it (a number above the
  run's `ended_n`) has ended with a plan or none (`saw`): such a task goes to the planner, not to a worker, and once a
  round has left it whole, to a worker again. The order of events decides, never the clock, so events in one second
  are told apart. `run_of` names the agent of a work job on the task that has not ended
  while its run is among the live ones: the task waits for that run to settle. `reviews` counts the review runs of
  a task that were given a finding (started at or after the change that made it: `started_seq` against
  `created_seq`) and are no longer running, and `awaits_review` is true while no review of the task runs and fewer
  than `most` (the policy's `reviews`, 2) have: reviewers check a finding until it is settled or that many left it open.
- `marks`: `gone` is true for a retracted, superseded or dropped status, the end of a node that carries a mark for review. `troubles` holds `Trouble`, its labels and its counted texts, which `audit` re-exports.
- `tidy`: what the `TIDY` role is for. `duplicates` groups the current findings of one area that are similar into sets,
  from the pairs the check for similar nodes found (a chain of pairs makes one set); `moot` lists the open tasks that
  are part of a goal that is met or dropped and of no open or later goal (`outlived`, from the statuses of a task's
  goals, which also keeps the findings of a settled task from a review), and `parked` those part of a later goal and
  of no open one (such tasks are no ready tasks either); `audit::contradictions` finds the nodes that current
  nodes both support and oppose (the audit's own rule), `marked` lists the nodes with a mark that are not gone, each with the cause of its mark, and `behind` lists the areas that gained `after` nodes since their summary, and `mess` joins these and `places::loose`, keeping the current ones. `Mess::items`
  counts each set, each moot task, each loose goal or task, each contradicted node, each marked node and each area behind its summary once, `Mess::lag` is the most nodes an area gained since its summary, `crowded` is true from twice `tidy_at` items or twice `limits::SUMMARY_AFTER` of lag, and `messy` is true from `at` (the policy's `tidy_at`, 5) items on.
  `changed` is true until a tidy run has ended, and again once the graph changed (a newer change than its `ended_seq`),
  so the order of events decides, not the clock. `tidies` tells the changes (`status`, `retract`, `supersede`, the edit that clears a mark, `REVIEW_CLEARED`, the add of a summary, and a `part_of` link, which places a loose node) that
  settle a node; a run is told to change at most `limits::TIDIED` (20) nodes.
- `render::tidy`: `matter` writes the brief's section: when the mess holds a `Project` (the summary of the whole
  project is due: the one before, the runs since and the goals), only that job, with the one before and the goals (at
  most `MOST_LISTED`); else the items to tidy, then the sets of duplicates (each with the refs
  of its findings), the moot tasks, the loose goals and tasks, the contradictions, the marked nodes with the cause of their mark and the areas behind their summary, by id and title, at most `MOST_LISTED` (10) of each.
- `schedule`: what the scheduler starts. `schedule` decides from a `Picture` (the names of the live runs, the count
  of ready tasks, whether planning is `Due`, `Welcome` in a free slot or `Not` (`Planning`), how many tasks await
  a review (`reviews`, one run each), the runs spent, the jobs so far, the open goals, the silent runs
  in a row, the items to tidy, the largest lag of an area behind its summary, whether the summary of the whole project
  is due (`overview`) and whether a tidy run lives; a planner is `Due`, `Welcome` (replannable) or `Not`, and a
  `Welcome` one counts as demand only while the free slots outnumber the ready tasks and reviews, and a tidy run while
  no tidy run lives and either the summary of the project is due, the slots left free beyond all that hold a run, once
  `messy`, or the mess is `crowded`, twice the items or twice the lag; and the live runs whose agent has not called Hypha yet, `unheard`) and the `Limits` (workers, runs, the `policy`): `Silenced` once the policy's `silent` (3) runs in a row never called Hypha,
  `Start` with the `names` (`a<N>`, counting on from the jobs so far, skipping live ones)
  that the work can fill, the runs left allow and the silent runs in a row and the `unheard` ones leave below `silent`, `Paused` when work is left and the runs are spent, `Still` with the
  open goals when nothing is due and nothing runs, else `Rest`. `worker` builds the words of `hypha work <name>`, and
  `started`, `unstarted`, `paused`, `silenced`, `still` and `failed` (a step of the cycle that failed) are what the server
  says. `still` names what holds the open goals, each a `Hold` that says whether it passes by itself: `holds` says what
  holds a task from its `TaskState` (held by a run, which passes, and by a run that went quiet, which Hypha takes back
  about 90 s after its last beat; waits on others, which passes, or on a question to the human, which does not; waits
  for a planner, moot, later), `planning_hold` the planning turn (held by the human, who plans by hand, which waits for
  the human and names `GIVE_BACK`; held by another, which passes; or nothing new since its last round), and `holding` keeps the first `MOST_HELD` (3) tasks, then the turn. When every hold passes it says
  that it waits on work in progress, with nothing for the human to do, else that it waits for the human; no text holds
  a countdown, so the server, which says a project's notice only when it changes, says it once. With nothing to name it
  says that is a fault of Hypha.
- `render::jobs`: what `hypha work` says: `assigned`, `idle`, `settled` (concluded, dropped, handed back, left
  without a result, or silent), `silent` (a planning, review or tidy run that never called Hypha), `planned` (nodes added,
  statuses changed), `reviewed`, `tidied` (nodes retired), `traced` (where the command's output is
  kept), `under_review` (the settled task whose findings a reviewer gets), `unfinished`, the checkpoint note of a
  run without a result, cut at `MOST_UNFINISHED_CHARS` (400), and `leftover`, a line of what one run left, cut at `MOST_LEFT_CHARS` (400). `reclaimed` is the line for a run whose beat lapsed (the tasks open again, the planning turn free), `LOST_HOW` how its job ended, and `taken_back` what its own `hypha work` says when it settles afterwards.
- `health`: compares SQLite's version with `LEAST_SQLITE` (3.51.3) and the journal mode with `JOURNAL` (`wal`).
- `answers`: each `Failure` has a `Code` (`exists`, `missing`, `storage`, `protocol`, `argument`, `refused`,
  `conflict`, `similar`), printed after the first line of its message.
- `values`: `Node::lacks_evidence` (a current finding without refs or a finding it derives from, rule 5, unless
  `Node::no_result`: its title starts with `No result: `);
  `Agent::crowded` tells when another recent process acts under the same name; `EVERYONE` (`all`) is the recipient of
  a hint to all.

## Notes

- Pure: no I/O, no clock, no randomness, no environment and no dependencies, held by `cargo xtask shape`. Time and
  entropy come in as parameters.
- Every message to a user or an agent names the fix.
