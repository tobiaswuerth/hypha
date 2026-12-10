# Changelog

What changed for users, newest first.

## Unreleased

## 1.8.8 - 2026-12-10

- Building Hypha from source: the gate refuses a file the build reads that git does not track, such as a page or
  template caught by an ignore rule, so that a clean checkout builds what yours built; and it names a tracked file it
  cannot read instead of reading it as empty.

## 1.8.7 - 2026-12-10

- On Linux and macOS, Ctrl+C, SIGTERM or SIGHUP no longer leaves an agent running without a `hypha work` to watch it.
  `hypha work` ends its agent with every process the agent started and settles the run, which hands the task back;
  Ctrl+C on `hypha serve` in a terminal reaches its `hypha work` processes, which do the same.
- Two writers of one file at once, such as two `hypha serve` listing their projects or two saves of a layout, no
  longer fail with "Access is denied" or "cannot find the file", or leave a file mixed from both: each stages its
  text in a file of its own. A file is flushed to disk before it takes the place of the old one, so that a crash
  leaves the old text or the new one.

## 1.8.6 - 2026-12-09

- Text that you or an agent write, a title, body, tag, ref, note or any other argument, may no longer hold a control
  character other than newline and tab, nor a character that turns the writing direction. Such text was stored as
  it came and printed as it was, so an agent could set the title of your terminal, clear it or hide text in what
  `hypha status` or `show` print. A line that ends with a carriage return and a newline is kept with the newline
  alone.
- A title, `hypha drive --command` and `--model` are held to one line by every line break of Unicode: the line feed
  and carriage return, the line and paragraph separators (U+2028, U+2029), the next line (U+0085), the vertical tab
  and the form feed. A command or model of two lines was kept, but a default saved from it could not be read back.
  `hypha drive --command` also refuses a command that opens a quote it does not close, whose rest was swallowed into
  one word.
- A title, a finding given with `conclude --finding` and the reason of `conclude --nothing` need a letter or a digit:
  one of only invisible characters or marks, like a zero-width space or "---", is refused with the fix.
- A finding added with `add` or `conclude --finding` may no longer start with `No result: `. That title marks what
  `conclude --nothing` records, which the audits spare from asking for evidence and review, so a finding written that
  way escaped them.
- A run no longer ends its agent when one beat finds the store busy for 5 s. Such a beat is skipped while the last
  beat that landed is younger than 30 s, the life of the run's record; the agent ends only when no beat lands for that
  long.
- `hypha serve` in a project whose store cannot be opened, as when it is damaged or was written by a newer Hypha,
  stops with the store's message and its fix. It started without the project on its list and said nothing.
- On Windows, a run no longer stays running after its agent's command has ended while a process that command
  started still runs, such as a helper or a server of the harness. The run ends with its command, and the processes it
  left behind end with it, as on Linux and macOS.
- An empty or blank `HYPHA_HOME` counts as unset, so Hypha falls back to `.config/hypha` in your home folder. Without
  any home folder, `hypha serve` asks you to set `HYPHA_HOME` instead of keeping its list of projects in the working
  folder, where it also read `templates.txt` and read and wrote `layout.json`.
- One line of a trace nested thousands of levels deep, which an agent can print, no longer breaks the dock of traces,
  a tool call's input included: a line is read and shown to 32 levels. A line cut for its head or body is no longer
  cut inside a character such as an emoji.
- The trace of a run reads a call to hypha on the command line as a shell reads its words, quoted parts and
  `--key=value` included: `hypha add --kind finding --title "<title>"` reads as the finding it added, where it said
  "added a node". It no longer marks a command that passed as failed because its output mentions an exit, like "retry
  exit 7 times": it reads an exit code only from a line that says nothing else.
## 1.8.5 - 2026-12-09

- A call that only reads no longer locks the store as it closes. When it closed last, it took the store's exclusive
  lock to fold the write-ahead log into `store.db`, and a reader that kept opening the store could make a writer fail
  with `stayed busy with other calls for 5 s` on a slow disk. A call that writes still folds the log in, so the log
  stays bounded; after a read, `store.db-wal` and `store.db-shm` may stay beside `store.db` until the next write.
- A long wait of the map that gets no dummy points, such as one of many from a finding with a dozen followers, no longer
  runs straight through the boxes between its ends. It passes each row through a gap beside the boxes there, on one line
  where it can.

## 1.8.4 - 2026-12-09

- A wire of the map no longer cuts through the boxes beside it. It crosses each row it passes straight down, leaves a
  finding or another short box straight down to the foot of its row, and comes into one straight from the top of its
  row, so it bends only in the gaps between rows.

## 1.8.3 - 2026-12-09

- The wires of the map no longer swing away from their ends. A wire that passes rows could run hundreds of pixels to
  the side, towards the middle of the map or against the border of a goal, and cross the wire beside it; its points now
  stand between its ends, on one line where the rows have room, and the boxes stand where they did.

## 1.8.2 - 2026-12-09

- On Windows, calls that wait for the store take it in turn. Before, a waiting call polled with growing pauses and
  calls that came later could take the store first, again and again, so that with several agents calling at once one
  call could be refused with `stayed busy with other calls for 5 s` while the store was free most of the time.

## 1.8.1 - 2026-12-09

- Claiming, concluding and orienting read the store a fixed number of times instead of several times per task, so they
  hold the store's write lock about four times shorter in a project of 300 tasks, and other agents wait less for it.

## 1.8.0 - 2026-12-09

- A summary of the whole project, off by default: `hypha policy --set overview=<runs>` has a tidy run write it every
  that many runs, ahead of other runs, from the one before and what changed since. Each of its lines names the nodes it
  rests on, and Hypha refuses an agent's summary without a line, a line that names none or an unknown id, and an agent's
  summary of an area that would supersede it; yours it takes as you write it. Every brief then names it as the entry
  point, with when it was written and how many runs ago, and says that the graph holds where they disagree. A run that
  ends without the summary makes the next one wait another `overview` runs.

## 1.7.1 - 2026-12-09

- The processes that a trace lists under a run no longer take in system processes whose long-gone parent had an id
  that the run's command holds now: a process that has run longer than the one its parent id names is no child of it.
- `hypha conclude` with no task claimed gives back a planning turn that `hypha next --claim` gave you, so that the
  scheduler plans on at once instead of waiting up to 10 minutes for it to lapse; with a finding or a reason it is
  refused with the fix. While you hold the planning turn, `hypha serve` says that it waits for you and how to give the
  turn back, where it called that a fault of Hypha, and `hypha status` and `hypha next --claim` say how too.

## 1.7.0 - 2026-12-09

- A run whose agent called Hypha with arguments it refuses, such as an unknown parameter over MCP, no longer counts as
  a run that never called Hypha, so it no longer moves the scheduler toward its `silent` stop. A command line that
  `hypha` rejects before it opens the project still counts as no call.
- More agents work at once when you let several: a slot that the ready tasks and reviews leave free starts a planner
  beside the other runs, at once after a round that added work and on news otherwise; each task with findings to
  review gets its own reviewer at the same time; and a free slot tidies a mess of the policy's `tidy_at` items beside
  other runs, not only when nothing else runs. When fewer agents or runs are left than work is due, ready tasks take
  them before reviews. A round that added nothing is not repeated on findings or verifications alone, by any path:
  only a new goal, question, decision, hint or answer, a task handed back, a failed check, a goal whose tasks all
  settled since, or the one more round of an unmet goal starts the next. Findings of tasks whose goals are all met or
  dropped get no reviewer. No more runs start than the `silent` limit still allows while the live ones have not called
  Hypha yet, so a broken command stops after `silent` runs, not after as many as agents run at once.
- A planning round may add as many tasks as agents work at once when that is more than the policy's `tasks`, and its
  brief asks for that many tasks that can start, each on other files or another avenue, where the goals hold work that
  stands alone.

## 1.6.0 - 2026-12-09

- The view's bar holds what you use while agents run: Start or Pause, the agents at once, how many are at work of how
  many you want and why fewer or more run, the runs spent, and the scheduler's state with what it said last. What you
  set up once moved into Settings, a dialog opened from the bar: the scheduler (template, command, model, runs per
  start, check time), your default, the roles, the layout (save as default, reset to the default or to the built-in)
  and Stop. The Drive, Scheduler and Roles panels are gone; a layout saved with them loads without them. What
  Settings refuses is said in the dialog beside what failed, Start and Pause answer in one short line that a press
  closes, the bar keeps to one row at 1024 px, and the form to open a project no longer covers the notice.
- A change of the agents at once, by − and + or a typed number, is saved and shown at once, on its own: it no longer
  sends the half-typed settings of the scheduler with it, a typed number is no longer lost, and the field no longer
  falls back to the old number when an older look arrives after the change.
- Your default scheduler setup: Save as my default (`hypha drive --save-default`) keeps the command, model, agents at
  once, runs per start and check time in `drive.txt` in Hypha's home folder, and `hypha init` and a project opened in
  the view take from it what they have not set while they have no command; Use my default (`hypha drive
  --use-default`) writes it over a project's own. A project without a command cannot be saved as your default, and a
  `drive.txt` that cannot be read never stops `hypha init` or the opening of a project: the built-in setup applies and
  Hypha says what is wrong with the file. A command is at most 4,000 characters long.
- A default playbook that is missing or broken no longer makes `hypha init` fail after it created the project, which
  left a second `hypha init` saying the folder already holds one: the project is created without the playbook, and
  `hypha init` and Create in the view say what is wrong and that `hypha playbook --apply <name>` takes it up once
  fixed.
- The Node tab shows only while a node is chosen. A second click on the chosen node, a click on the map's background
  or Escape lets it go, and its area shows the tab it showed before. The Panels menu lists Node only while a node is
  chosen.

## 1.5.0 - 2026-12-09

- A large map is quick again: a pan, a wheel zoom or a drag no longer draws the map anew. On a map of 1,500 tasks with
  their findings in 40 goals, a step of a pan, a zoom or a drag took 0.5 to 0.9 s in Chrome and now takes about 25 ms.
  Zoomed out until no text can be read, a node is drawn as its shape alone and no wire is dashed; zoomed in, the map
  draws what lies about the view.
- The map has controls in its top corner: the − in a goal's frame folds the goal into one node that counts its tasks
  and their states and carries the ring and sign of a run at work inside it (a click or Enter unfolds it), Fold
  sub-goals and Unfold all fold and unfold every sub-goal at once, Focus goal folds every goal beside the chosen one,
  Notes hides the findings and other notes, Pack goals lays each top goal out on its own and packs them to the shape
  of the map, and Fit shows the whole map. The map keeps these choices for each project. The link of a task an agent
  holds unfolds the goals around it. The buttons are off while no project is open, and Focus goal says why it is off
  while the chosen goal is not on the map.

## 1.4.0 - 2026-12-09

- Only you set the goals at the top: a goal or task an agent adds must name, with `--parent`, a goal or task of yours
  or one under it, and Hypha refuses one without, with the fix. An agent's unlink that would take a goal or task out
  from under all of yours is refused too. The planner's brief says so, and a goal it adds for what a task waits on
  names the task's goal. So the map no longer shows an agent's tasks outside your goal, nor a goal of its own.
- A goal a worker hands back with `--blocked` on a task of no goal is part of that task.
- The tidier gets the goals and tasks that agents left outside your goals in a store written before, as items to
  tidy, and puts each under the goal it serves or drops it.
- An agent's goal or task is part of a goal or task, never of a question or finding, and only of goals that are open
  or later: one under a met or dropped goal is refused, as is `--blocked` on a task whose goal is met or dropped.
- An agent's unlink is refused when it would leave any goal or task under it outside your goals, and only you link or
  unlink your own goals and reopen one of them that is met or dropped. No `part_of` link may make a node part of
  itself through others, for you either.
- When no goal is open, an agent's `orient` and `next` say that only you set goals and that it may ask you with a
  question or end, instead of telling it to add one. Your own answers are as before.
- The map draws a met or dropped goal while a goal under it is open, so that the open sub-goal stays inside its
  parent's frame instead of standing on its own.

## 1.3.1 - 2026-12-09

- The view folds an area that stands beside others, such as the tabs on the right, to a narrow strip at its side with
  its tab titles written down it, instead of a column as wide as its titles; pressing one of them unfolds the area on
  that tab. An area in a column still folds to its heading. The up and down keys walk the tabs of a strip, and in a
  folded area the arrow keys move the focus without unfolding it. A border next to a folded area moves the nearest open
  areas around it, and one with no open area on a side no longer gives a folded area room. A column or row whose areas
  are all folded counts as folded: it takes only the room its headings or strips need, and the border beside it moves
  nothing. A strip with more tabs than it holds scrolls without a scrollbar, so that it keeps its width, and the
  keyboard focus stays on the tab or fold button that unfolds or folds an area.

## 1.3.0 - 2026-12-09

- Setup offers command templates for ten agent harnesses instead of four. The built-in templates now come with the
  program, so new ones reach existing installs: Hypha no longer creates `templates.txt` in its home folder. Write one
  there to add a template or to replace a built-in one of the same name; an existing file, a full copy of the old
  defaults, keeps working and its entries win. Delete its entries to get the built-in ones as each release brings them.
- A malformed `templates.txt` no longer empties the list of templates: the built-in ones stay, and the view says what
  is wrong with the file and how to fix it. A byte order mark at its start is skipped.

## 1.2.3 - 2026-12-09

- The JSON that the view, the MCP server and the command line read is parsed with serde_json 1.0.157, which fixes two
  advisories of 1.0.154 (RUSTSEC-2026-0649, a `RawValue` read from a map without validation, and RUSTSEC-2026-0650, a
  stack overflow on deeply nested input). Crates that were yanked move to releases that are not: serde 1.0.228, and
  pin-project-lite 0.2.19 and sha2 0.11.3, which the MCP server builds on.

## 1.2.2 - 2026-12-06

- `hypha serve` no longer repeats a line every second while a run that went quiet waits to be taken back: the line
  says that Hypha takes it back about 90 s after the run's last beat instead of counting down, and the planning turn
  is named without the minutes left. When everything that holds the open goals passes by itself, a run at work or a
  quiet one, the line says that it waits on work in progress, with nothing for you to do, instead of "waits for you".

## 1.2.1 - 2026-12-06

- A run that died with a killed `hypha serve` no longer holds the planning turn for up to ten minutes when its project
  is paused: the restarted server takes back a lost run's tasks and planning turn in every project it shows, paused or
  not, about 90 seconds after the run's last beat, and says so.

## 1.2.0 - 2026-12-06

- A planner no longer gives up on a goal silently: when a goal's tasks are all settled, it is not met, and a planning
  round left it as it was, one more round follows that lists it under UNMET and must act on it: mark it met, add the
  most promising way not tried yet, park it or drop it. A goal that round leaves too reaches Needs you as UNMET, with
  the commands to add another way or mark it met.

## 1.1.0 - 2026-12-06

- The Map draws one graph of the whole project on one plane instead of a map for each goal: each open goal is a framed
  group around its tasks and notes, with its title, id and state in its header, and a sub-goal is a frame inside its
  parent's frame, with a wire to the task it blocks. Waits between tasks of different goals are ordinary wires, and a
  task of no goal stands outside every frame. Frames never overlap. A goal's start and target are gone: its frame says
  which tasks it holds, and its header and hint say where it starts and when it is met. A tab of Goals now marks its
  goal's frame and centres the map on it, and a click on a frame chooses and opens its goal.

## 1.0.1 - 2026-12-06

- A question to you no longer stops an unattended project: before the project rests on a question nobody answered, one
  planning round takes it up, decides it with a decision linked to the question where work waits on it, and plans on;
  it leaves the question to you only when it needs what only you have, an account, money, a secret or a preference.
  You can still answer otherwise. The planner's agenda names who asked each question and to whom.

## 1.0.0 - 2026-12-06

- Hypha 1.0: within version 1 a store written by an earlier release migrates itself on its first use, and the command
  line, the tools agents call and the JSON the view answers change only by additions.
- The Node tab reads at a glance: one header with the kind, the id, the state as a chip in its colour and the title;
  then the few facts that matter (what it is done or reached when, its area, who holds it and until when, its last
  checkpoint, what it waits on or is stuck on, its review marks, who asked it, its refs) as a list of two columns;
  then its body, folded when it is long; then its links grouped by relation, each with a count. Its history and the
  full record that `hypha show` prints are folded below. Refs that are ids open their node and refs that are web
  addresses open in a new tab, and long words and any script wrap inside the tab.
- The controls of the scheduler (its state, the agents at once, the runs spent, Start and Pause) and Save as default,
  Reset layout and Stop are a panel of their own, Drive, that moves, docks, folds and hides like the others. The
  built-in layout puts it beside the Scheduler across the top. The bar above the panels keeps the projects, the live
  status and Panels, a menu that hides any panel and shows a hidden one again beside its neighbours. A layout saved by
  an earlier version gets the Drive panel as a strip across the top. The state of the scheduler, its agents at once
  and its runs spent show once, in Drive; the Scheduler keeps its form and what the scheduler said last. The tabs of
  an area wrap onto a second row when they do not fit, so every tab stays in reach. The Panels menu closes on a press
  outside it or when focus leaves it, Escape returns focus to Panels, and a toggle keeps the focus on its item. A
  hidden Scheduler stays hidden in a project without a command; Drive then says so and offers to show it. Hiding the
  tab in front of an open node brings the Node tab forward.
- A label on the map is cut to the width of its box, also when its letters are wide, with the whole title in its
  hover text.
- The panels of the view always fill the whole window: on a wide window, or with little in its panels, the areas
  no longer stop short of the right edge, after a resize of the window and after a saved layout loads.

- The policy keeps five keys: `reviews`, `attempts`, `tasks`, `silent` and `tidy_at`. The other limits are fixed
  values that the Flow shows with what they mean: `tidied` (20), `summary_after` (10), `idle_seconds` (a day),
  `long_seconds` (two hours), `plan_seconds` (ten minutes) and `proof_seconds` (a minute). A stored value of a key that
  is gone (these six, `obstacles` and `decisions`) is ignored and dropped the next time the policy is written;
  `hypha policy --set` of one is refused with the keys left, and a playbook that lists one applies the rest and says
  what it ignored. A role's prompt may still name `{tidied}`, which a brief fills with 20.
- One role consolidates the graph. The tidy role also re-checks the nodes marked for review (already so) and writes
  the summary of an area that is behind it, with `hypha add summary ... --area <area>`, which replaces the old one; the
  areas behind their summary count as items toward `tidy_at`. Gone: the task "Summarise <area>" that a driven project
  added for such an area, and the scheduler's step that added it. The tidy brief lists the areas under BEHIND, and the
  `SUMMARY` concern now names the command that writes the summary. A tidy run may also start while other runs live or
  tasks are ready, when the mess is large (twice `tidy_at` items, or an area 20 nodes behind its
  summary): it takes one free agent, never starts beside another tidy run, and still waits until the graph changed
  since the last tidy run ended. The Flow shows it as a state of its own, "The graph is a heavy mess".

- The decide role and the rethink role are gone, and with them the policy key `decisions` (a stored value is ignored
  and dropped the next time the policy is written; a playbook that lists it, or a role `decide` or `rethink`, applies
  the rest and says what it ignored). A file `.hypha/roles/decide.md` or `rethink.md` is ignored, and the roles panel
  says so and tells you to delete it. The plan role does their work: it checks a goal whose tasks are all settled
  (marks it met, or names three ways not tried and adds the most promising), and a question to you goes straight to
  Needs you, without runs that try to answer it first. Your answer is news for the planner, whose agenda lists each
  answer since its last round under ANSWERED, and who turns it into tasks or a decision. Decide yourself is gone from
  Needs you. A run of a role that was taken out stays in the history of runs but follows and is followed by no role in
  the Flow.
- A finding that the review runs the policy allows (`reviews`) left open stays unverified and no longer reaches
  Needs you while a project is driven: the knowledge list still marks it, and a project nobody drives lists it as
  before. The policy key `reviews` now reads "review runs a finding gets before it stays unverified". A node marked
  for review is no longer the reviewer's work: it is an item of the tidy role (counted toward `tidy_at`), whose brief
  says to read what it rests on and clear the mark, change the node, or retract or drop it, and a mark the tidier could
  not settle does not reach Needs you either while a project is driven. The look carries `asking` on each concern, which
  says whether it is asked of you.

- A task whose runs ended without a result as often as `attempts` (2 unless set) is stuck, and Hypha no longer adds a
  goal that clears the way for it or a question to you. Gone: those automatic goals, the policy key `obstacles` (a
  stored value is ignored and dropped the next time the policy is written; a playbook that lists it applies the rest
  and says it ignored it) and the question "what should change?". In their place no worker gets a stuck task again
  until a planning round changed it (split it into parts, edited its title, body or criterion, changed its status or
  linked a new blocker), and the planner's agenda lists it under STUCK with what its runs left. The planner splits it,
  takes another approach, parks it as later or drops it, and asks you only for what only you have. A stuck task that a
  planning round left as it was reaches Needs you once as STUCK, a task you can open, split or drop. A worker's
  `conclude --release --blocked` still makes a goal the task waits on.

## 0.9.8 - 2026-12-06

- A goal's check that a signal ends, as when it crashes or the system kills it, says that it ended by a signal; it used
  to say that it ran out of time, which sent the planner after a timeout that never happened. Only Linux and macOS end
  a process this way.

## 0.9.7 - 2026-12-06

- A playbook that names one role twice is refused also when its two headings space the name apart differently, like
  `[role work]` and `[role  work]`, where the second used to replace the first without a word.

## 0.9.6 - 2026-12-06

- A trace pane whose read fails on the way, as when the connection drops, says so once and reads again at the next
  look, and drops the note once a read gets through; a trace the server refuses still stops being read.
- Stopping hypha serve asks with words that hold on every system: an agent still at work may be ended with it, so
  pause first and stop once the agents are done to let them finish.
- `hypha status` lists under NEEDS YOU everything the view lists under Needs you: a deadlock, a node marked for review,
  a finding without evidence or verified by its author's test, and a claim held too long no longer go unmentioned there.

## 0.9.5 - 2026-12-06

- A task handed back while a planning round runs makes the next round due, so the project no longer stands still with
  nothing under Needs you when a worker hands a task back to the planner during its round.

## 0.9.4 - 2026-12-06

- The map shows every wait: one that makes a loop once a sub-goal is a box, or that is a real deadlock, is drawn as a
  wire that runs back up, a task that waits is never drawn as a start, a task of another goal that is already settled
  gets no stand-in, and arcs across several rows are routed through the rows between them for the usual plans.

- The map of a goal is a layered drawing: every task, and every finding a task left or follows from, stands in a row
  below what it follows from, with wires that bend through the rows between and an arrow at the head, so that
  blockers, parts and the chain task, finding, task read top down; findings of one task pile up into a stack with a
  count, a row wider than the map wraps into balanced rows, and the same snapshot is always drawn the same. A sub-goal
  is a box on its parent goal's map, with the wire to the task it blocks and a click that opens its own map; a task
  that belongs to no goal is drawn on the map of the goal it follows from, or under a No goal tab; the link of a task
  an agent holds opens its goal and centres the map on it, and the goal tabs count the running tasks with those of
  sub-goals. A wait on a task that another map draws shows as a small dashed stand-in with its id and state, which
  opens that map; dragging and zooming the map no longer lay it out again, and large or dense plans lay out in a few
  tens of milliseconds.

- A trace pane stops following the moment you turn the wheel up or press Page Up, also in browsers that scroll smoothly
  over several frames, where it could pull you back to the end before.

## 0.9.3 - 2026-12-06

- Tasks can no longer wait on each other in a circle. A task waits on what blocks it (`--after`, `--blocks`, a
  `blocks` link) and a goal or a task on its parts (`--parent`, a `part_of` link), and a link that would close a circle
  of these is refused with the circle named and the command that unlinks its newest link, whichever way the link is
  made (`add`, `update --link`). A store that already holds such a circle shows its tasks as "deadlocked with" the
  others on the map and in the task's tab, lists the circle under DEADLOCK in the planner's agenda with the command
  that breaks it, makes a planning round due, and puts it under Needs you at once, or, while the project is driven,
  once a planning round left it in place. A refusal names only a link that exists: when `add` closes the circle with
  two of its own flags, it names the stored link to unlink, or asks to leave one flag out; a long circle is named by
  its first and last three steps.

## 0.9.2 - 2026-12-05

- A trace pane follows the newest entry until you scroll up yourself, however its rows are trimmed or resized, and follows
  again when you scroll back to the end or press the follow button.

## 0.9.1 - 2026-12-05

- Several servers on one project can reclaim the same lost run without one of them failing: a run's claims are freed
  in one step, so each is freed once. The scheduler's line for a task held by a run that went quiet now says when it
  is free again ("t-0001 is held by a4, whose run went quiet: free again in about 45 s") instead of telling you to
  press Start, and lost runs no longer count toward the runs of one start.

## 0.9.0 - 2026-12-05

- A Flow tab beside the Map draws the scheduler as a state flow chart: the states it tries in order (numbered, left),
  the roles they call (middle, each with its runs, those live now in the colours of their agents, mean and median
  duration and a bar of how its runs ended), what the roles write and may call (right), the places it rests in (below),
  and curves that return what a role wrote to the states it causes. Every limit and interval that bounds a state, a
  role or an edge sits on it as a chip such as "reviews 2"; click one to change it in place (a policy limit, the agents,
  runs or check seconds of the scheduler, or a role's minutes), with its range and meaning beside the field, a Reset to
  the default, and a refusal shown where you typed. Fixed intervals are greyed with their meaning. "Who follows whom"
  adds arcs between the roles with how often one followed another and the mean gap, and a click on a role opens its
  editor. The bar over the chart lists the playbooks with the default marked: Export saves this setup under a name
  (Replace when the name exists), Apply writes one into this project and Set as default makes new projects start from
  it. The tab fetches its data only while it shows and at most every five seconds, draws the chart again only when it
  changed, and its live runs pulse by opacity alone, not at all for a reader who asked for less motion.
- The scheduler is data now: a flow describes which state of the graph calls which role (a task named or held, a
  finding to review, a question to decide, a goal without an open task or whose tasks are all settled, a ready task,
  news since the last planning round, a mess to tidy, nothing due), what each role may call and how its job ends, what
  it writes back into the graph, and which write feeds which state, in the order a job tries them. Every node and edge
  names the limits that bound it with their values: the policy's keys, the agents at once, the runs per start, the
  seconds a check may run, a role's minutes, and the fixed intervals you cannot edit (the scheduler's beat, the beat of
  a job, how long a run stays listed, the claim lease). A new call of the view, `/api/flow`, answers it with what
  happened (per role the runs, how they ended and how long they took; and which role followed which, with the mean
  gap), the policy, the drive and the playbooks, and only while the flow is asked for.
- Playbooks: a project's setup without its graph (its policy, its agents, runs, check seconds and model, and its edited
  roles) kept as a file `playbooks/<name>.txt` in Hypha's home folder. `hypha playbook` lists them, `--export <name>`
  saves the project's (`--replace` to overwrite one), `--apply <name>` writes one into a project and changes only
  what it lists, and `--default <name>` makes one the default, which `hypha init` applies to a new project and says
  so. A broken file is refused with its line and the fix.
- While a project is driven, a node marked for review is the reviewers' work: when a finding or decision it rests on is
  superseded or retracted, a review run gets the node, the cause of its mark and the rule (clear the mark with
  `hypha update <id> --reviewed` if it still holds, change it, or retract or drop it). Needs you lists a marked node only once
  as many finished review runs (not a lost one) as the policy's `reviews` (two unless set) left it marked, and its subject says how many did; in a
  project nobody drives it shows at once, as before. A review run's line now says `reviews <id>` instead of `reviews
  findings <id>`.
- A project has a policy: the limits and intervals its scheduler and roles keep, which were fixed numbers before, are
  now thirteen settings of the project, each with a default equal to the old number and bounds. `hypha policy` lists
  them with value, default, unit and meaning; `hypha policy --set reviews=3` changes one (as many as you like in one
  call, and a call with a bad item changes nothing) and `hypha policy --reset reviews` returns it to its default. They
  are: `reviews`, `decisions`, `obstacles` and `attempts` (how many runs come before Hypha asks you), `silent`
  (runs that never call Hypha before the scheduler stops), `tidy_at` and `tidied` (when a tidy run is due and how many
  nodes it may change), `tasks` (tasks one planning run may add), `summary_after` (nodes behind a summary),
  `idle_seconds` and `long_seconds` (what the audit calls idle and long), `plan_seconds` (the planning lease) and
  `proof_seconds` (between two runs of a check). The view's look carries the list, and the view sets it through the
  same command. A role's prompt may name `{tasks}` and `{tidied}`, which each brief fills.
- The flow shows the reclaim of lost runs: a fixed limit of 90 seconds after a run's last beat, which cannot be edited,
  and `lost` among the ways a job of every role ends, which the history counts.

## 0.8.1 - 2026-12-05

- A driven project no longer stands still with work left and nothing running. Two causes are gone: a run whose `hypha work`
  died (the server ended it, a crash, the machine slept) kept its task and the planning turn until their leases lapsed,
  so it is now reclaimed a minute and a half after its last beat and its job ends `lost` (not a try, not a silent run, not
  a review); and the summary step reused the same 8 ids, then failed on every beat before any run started, so ids now
  come from the entropy of each beat and a failing step is said in the view without holding up the others. A scheduler
  that waits says what holds each open goal, and stale and long claims show under Needs you again.

- The view costs `hypha serve` less with agents running: the processes of the machine are listed once every 2 s for
  all open traces together, and a look at a project that did not change since the last one answers in a few bytes
  instead of the whole project.

- A claim made for a run, and each renewal of it by the run's agent, lasts until the run's end and a minute of grace, not an hour or a quarter of one; claims by hand keep their lease.
- A trace pane shows what the agent thinks and says as rows of its summary (a burst of thoughts as its newest one), the
  card says what it thinks while that is the newest word, and `thinking` is on in every new pane, in both modes, until you
  switch it off for that pane.

## 0.8.0 - 2026-12-05

- The view shows who works where: each live run has one colour and a card in the Agents panel (oldest run first) with its
  task, its time bar and the minutes left, the newest milestone of its trace and a state icon (working, waiting,
  blocked, finished or ended without a result); its task on the map and its pane in the dock carry the colour and the
  icon. A trace pane opens as a summary of milestones (the brief, calls to Hypha, each command with its result, files
  edited, errors; runs of reads, edits and searches fold into one line) and All gives every line.
- The colours of the view follow their common meaning, the same on the map, in the lists, on the cards and in the legend:
  grey for what has not started (ready is no longer green), blue for work in progress, amber for what waits, red for
  what needs you or failed, purple for what is in review, green only for what is done and verified. The colour of an
  agent is a stripe, a ring or a border, never the colour of a state.
- A task that a live run holds no longer shows how long its claim lasts, since the run's own clock ends it first; the
  claim of an agent that nobody drives reads "reserved for 1 h more" or "reservation ran out 5 min ago".
- The view is lighter to run: a look repaints only the sections whose content changed, so a lease that renews, or a
  look that shows nothing new, builds no element; a pane scrolls once per frame and holds at most 200 rows.

## 0.7.0 - 2026-12-05

- Every panel of the view is a unit you can move: drag its tab onto the middle of another area to join its tabs, onto an
  edge of it to dock beside it, or onto an edge of the window to dock across all of it, and drag the bars between areas
  (or focus one and press the arrow keys) to resize them. An area folds to its heading. Each project keeps its layout in
  `.hypha/layout.json`; Save as default stores the layout you see in `layout.json` in Hypha's home folder for every
  project that has none of its own, new ones included, and Reset layout returns a project to it. A layout that is
  broken falls back to the default with a message. The side panel's Setup tab is now the two panels Scheduler and Roles,
  the Node and the Traces are panels that are always there (Traces starts folded and opens with the first trace), and the
  height of the dock, the folds and the side panel are no longer kept in the browser.
## 0.6.0 - 2026-12-05

- Every task has one named state, computed once and shown in the view: ready, running (held by an agent or a live
  run), waits on the nodes it waits for, waits for planning (a run left it unfinished), stuck on a question to you (once Needs you lists it: while a project is driven, after the decide runs left it open), moot
  (its goals ended), later, in review (done, with findings not verified yet) and done or dropped. A task on the map
  shows it under its id, in the node's tab it leads with it, and the ids in it open those nodes, so a blocked task says
  what it waits on. Hypha decides which tasks are ready from the same state, and a conclusion lists as ready only the
  tasks that are.
- A task or goal can wait as `later`: `hypha update <id> --status later` parks it, and `--status open` takes it up
  again. A later task is not ready and no worker is started for it, the tasks of a later goal are not ready, and a
  goal whose tasks are all settled or later is planned again. A planner sees what waits under `LATER`, with the goals
  each task serves, and takes up the one that serves an open goal best when nothing is ready.

## 0.5.0 - 2026-12-05

- A decide run answers the questions to you itself while a project is on. It lays out at least three options with
  what each costs and risks, chooses the one that serves the goals best, records it as a decision that answers the
  question, and turns it into tasks or a goal that blocks the waiting task; it leaves the question open only when the
  answer needs what only you have. It runs after a pending review and before planning and tasks, and each question
  gets two runs. Needs you lists a question to you only once two decide runs left it open, and says so. Answer it with
  a few words and one more decide run turns the answer into work, or press Decide yourself to hand it back with the
  choice left to the decide runs, who get one more run and must choose.
- A tidy run keeps the graph clean when it gets messy: once five items are to tidy, nothing else is due and nothing
  runs, an agent merges findings of one area that say the same into one that keeps their evidence, drops the open
  tasks of a goal that is met or dropped and settles the nodes that current nodes both support and oppose, then rests
  until the graph changes. An open task that is part only of goals that are met or dropped is no longer ready: no
  worker is started for it, and the tidy run drops it.
- A worker that cannot go on hands its task back with `--blocked "<what must hold first>"`, and Hypha makes that a goal
  the task waits on, under the task's goals: a planner plans it, and the task is ready again once it is met or
  dropped. In a driven project a task without a result after every second run waits on such a goal too, which keeps
  what the runs left, and asks you only after two of them did not help.
- While a project is driven, Hypha adds the task that summarises an area once the area is far behind its summary, and
  Needs you no longer shows what a role or a rule of Hypha settles itself: stale and long claims, goals whose tasks
  are all settled, untested hypotheses, areas behind their summary and idle tasks.
- Setup offers command templates for starting one agent from a file in Hypha's home, `templates.txt`, which Hypha
  creates with defaults for some well-known harnesses and never overwrites; other shows the free field.
- The Agents panel has a toggle, Follow live runs, that keeps a trace open for every live run and closes it when the run
  ends.
- The target of a goal floats below its plan while the goal is open; once it is met, wires run into it only from the
  done tasks that no other done task follows from.

## 0.4.0 - 2026-12-05

- A planner places each task it adds where it comes from: `--from` names the findings and tasks that led to it,
  several when several did, or the goal when it follows from nothing done yet, and Hypha refuses a planning run's
  task that names none (a part of a task, `--parent <task>`, follows from that task).
- The map of a goal flows from the start at the top to the target at the bottom, wraps a wide step into staggered rows
  that fit the map's width, orders tasks so that fewer wires cross, and draws a small plan at full size. A task that
  follows from findings or tasks of the goal (`derived_from`) stands below the lowest of them, with a dashed wire from
  the finding that led to it, and only tasks that follow from nothing hang off the start.
- The view is laid out as a cockpit: the scheduler's controls in the top bar, what needs you, the goals and the agents
  in a rail on the left that scrolls as one, the map in the middle, and knowledge, runs, activity, setup and a node's
  detail as tabs of a side panel that folds away. The page itself no longer scrolls.
- A trace shows what an agent got back once: a harness that writes a copy of each result, or of a call's input,
  next to it no longer doubles the line, and a call's input no longer shows as something the agent said.
- The dock of traces has a Close all button that closes every open trace.
- Each panel of the rail folds and unfolds on a click of its heading, and Hypha remembers which are folded.
- While a project is driven, its reviewers verify the findings of settled tasks themselves: a finding goes back to a
  reviewer until it is verified or retracted, also when a review ran out of time or left it open, and Needs you asks
  you to verify one only after two reviews left it open, saying so, whichever of its tasks they reviewed. A project
  nobody drives still lists such findings for you.
- Whether a task that a run left unfinished still waits for the planner follows the order of events, not the clock:
  a part added, or a planning round begun, in the same second as the run's end counts only when it came after it.
  A store upgrades itself and keeps its jobs.

## 0.3.0 - 2026-12-05

- A goal can carry a check, a command whose exit code 0 shows that the goal is reached, set by you with
  `--check "<command>"` on `hypha add goal` or `hypha update`. While the project is on, `hypha serve` runs it beside
  the runs and marks the goal met once it passes; until then the planner sees what it said, and a check that failed
  after the last planning round starts the next one. Agents can neither set a check nor mark a goal with one met.
  `hypha drive --check-seconds` sets how long a check may run, 120 seconds unless set.

- On Windows, `hypha serve` opens no terminal window for the agents it starts, also when it runs without a console
  of its own, and stopping or killing it ends every agent it started. Before, a serve started without a console
  opened a window for each run that stayed open after it, and agents outlived a serve that was killed.

## 0.2.0 - 2026-12-05

- A trace no longer shows a garbled character where a read ended inside it, as at the end of what an agent has
  written so far or in a line longer than 64 KiB: the rest of the character waits for the next read.
- A task a run left unfinished goes to a worker again once a planning round has seen it and left it whole. Before,
  it waited until the planner split or dropped it, so a planner that did neither left the task and every task
  waiting on it standing, and the scheduler waited for you.
- The view fits the window and scrolls in its parts, never as a whole: the map on the left with the knowledge under
  it, and on the right what needs you, the agents, the runs, the goals, the scheduler, the roles and the changes; the
  scheduler and the roles fold away once the project has a command. Scrolling one part no longer moves another.
- Traces open in a dock at the bottom, as many side by side as you open, each with the run's name, role and task, its
  time as a bar of its role's minutes, and a pulse while it works. Each shows one line for each thing the agent said,
  called or got back, which opens on click; "as written" shows the lines as they are and "thinking" the thoughts. A
  trace follows the end only while you read the end, and otherwise keeps your place and offers "↓ N new". Drag the
  handle above the dock, or use the arrow keys on it, to change its height; Hypha remembers it. The view looks again
  every second, and each agent in the list has a Trace button and a bar of its time.
- A run that never called Hypha is told apart also when its agent's name runs again in the same second, and such an
  agent no longer shows in `hypha status` as having called just now: handing its task back at the end of the run no
  longer counts as a call of the agent. The message says the run does not count against the task.
- A task an agent hands back goes to no other worker until that agent's command has ended and its run is settled.
  Before, the next worker could take it in the same second: the task got its second try before the planner saw the
  first, and two such tries asked you a question.
- A run whose agent never called Hypha, because its harness did not pass it the brief, refused it or could not
  reach Hypha, now says so and counts against no task: the task goes back as it was, and a planning round that
  heard nothing is planned again. After three such runs in a row the scheduler stops starting agents and says what
  to check. The setup and the README now suggest passing the brief as `{brief}`: a harness that guards against
  instructions in files may refuse "read this file and do what it says".
- Stopping an agent ends every process its command started, not only the command itself, and so does a `hypha work`
  that dies where the system allows it. The view's server reports which processes a run has: `/api/trace` answers
  `processes`, each with its pid, its parent, its name and the seconds it has run, while the run lives.
- A name to act under (`HYPHA_AGENT`) is 1 to 32 letters, digits, `-` or `_`, as a name for `hypha work` already
  was: a name with a space, a path or a line break is refused with the fix, so that no name can break an answer.
- A store that cannot be read says to restore it or move it away and start afresh, and one that cannot be written
  says to check the access, instead of naming the file and SQLite's words alone.
- A run has 5 minutes, or the minutes its role sets (`minutes:` in `.hypha/roles/<name>.md`, or Minutes per run in the
  view). Every answer from Hypha says how much time is left and, once a fifth is left, to end now; when the time is
  up, Hypha ends the command.
- The planner adds at most three tasks in a round, each as much as one worker carries through in one run, so that work
  that builds on what it finds stays with one agent, and reads each goal's description. A worker adds no tasks: a task
  that a run left unfinished goes to the planner, who splits it into parts, instead of to the next worker.
- A run whose task another agent took meanwhile settles without error; before, a second run without a result on such
  a task left its job open, and every later run on the task failed the same way.
- An answer to a question is never refused as similar to another node: a second "Yes" to another question is added.
- The view opens the project you started it in only when the folder is that project or inside it, not when its name
  merely starts like the project's.

## 0.1.0 - 2026-12-04

- Hypha installs without a toolchain. A release holds a binary for Windows on x64, for macOS on Apple silicon and on
  Intel, and for Linux on x64 and arm64, and one command installs or updates it, as the README says under Setup. The
  binary needs nothing installed: it holds its C runtime on Windows and its C library on Linux. Each release carries
  its checksums, the licenses of the crates in the binary and a signed record of the workflow run that built it.
- `hypha serve` is the server: it serves the view of every project you opened and starts their agents. For each
  project that is on, it starts fresh agents named `a1`, `a2` and so on with `hypha work`, up to the project's number
  at once, and pauses after the runs one start may spend. When nothing is left to start it says why: no goal is open,
  or what waits for you. It keeps the list of your projects in `~/.config/hypha/projects`, or in the folder
  `HYPHA_HOME` names, each once however its folder is spelled; `--every` sets the seconds between two looks. `hypha web` and `hypha run` are gone.
- `hypha drive` sets for a project the command that starts an agent for one job, the model, how many agents work at
  once and how many runs one start may spend, and starts or pauses its agents. Beside `{brief}` and `{file}`, the
  command takes `{model}`, `{arguments}` and `{mcp}`, the path of a file that names Hypha as the run's MCP server.
- A run has a role, picked from the state of the graph: plan, work, review or rethink. Review checks the findings of
  settled tasks against their evidence and marks each verified or retracted. Rethink checks a goal whose tasks are
  all settled, and marks it met or adds other ways to reach it as tasks.
- Each role has its prompt, its model, further arguments for the command and the actions it may call. The view
  shows the roles and edits them; an edited role is the file `.hypha/roles/<name>.md` of the project, and Reset
  brings the built-in role back.
- A run may call only the actions of its role: its MCP server lists no other tool, and the command line refuses the
  others, as it refuses `hypha serve`, `hypha work` and the commands that are yours alone, with code `refused`.
- The view shows a goal as a map, from the start over its tasks to the target, with the findings, questions and
  decisions each task left beside it. Drag a node to place it, drag the background to pan, scroll to zoom, rest on
  a node for its state, and click it to read it; Tidy puts the layout back.
- In the view you add a goal with its target, how to tell that it is reached and where the project stands, answer a
  question an agent asked you, set the command, the model and the number of agents, and start or pause them.
- The view shows what a run's command writes while it runs: Trace, on an agent or a run, opens it as a digest of
  what the agent said, what it called and with what, or as written. Every run keeps what it wrote in `.hypha/runs/<number>.log`.
- `hypha work <name>` gives a fresh agent one job and settles it when the command ends: the task named with
  `--task`, a ready task, findings to review, or the planning. It runs the project's command, or the one after `--`.
  The command gets the job as a brief, in place of `{brief}`, or as the path of a file that holds it, in place of
  `{file}`. A task its agent concluded stays concluded; a run that ends without a result hands its task back with a
  checkpoint that says how it ended. `hypha stop <name>` ends a run's command from anywhere within seconds.
- The store gains a table for the project's settings the first time this version opens it; an older version still
  running then asks to be upgraded, so restart the agents after installing.
- `hypha init` creates the store and says how to put an agent to work. It leaves the project's `AGENTS.md` alone: an
  agent learns what Hypha wants of it from the brief of its run, and the MCP server sends an agent that has a brief
  to it.
- Every run of `hypha work` is kept in the store, with its role, how its command ended and what it left. After
  every second run that leaves a task open, handed back or not, the task waits on a question to you, which says what
  the last two runs left as the reason and which `hypha status` lists: answer it, split the task or drop it. A brief
  names the actions of its role, as tools or as commands, whichever the agent's harness offers. The store gains a table for these records the first time this version
  opens it; an older version still running then asks to be upgraded.
- Every command that one of Hypha's rules refuses now exits with 2, other failures with 1.
- When an agent's MCP session ends, its planning lease ends with it: a round in which it recorded nothing goes to
  the next agent at once, instead of blocking planning for ten minutes.
- The tools say that a finding given to `conclude` holds at most 120 characters, and that `answers:<question>` links
  an answer to the question it answers.
- A task splits into parts as the work shows it is too big: `hypha add task "<part>" --parent <task>` makes the task
  wait on its open parts, so that nobody claims it meanwhile, and the agent that split it hands it back with `hypha
  conclude --release`, no checkpoint needed. A task with open parts is not concluded, and when its last part settles,
  the conclusion says that the task is ready again, to check its own criterion.
- `hypha next --claim` plans a goal that has no open task before it hands out ready work, so that a new goal gets its
  first steps at once; the planning answer asks for a few broad steps, each with a criterion.
- `hypha review` and the `ATTENTION` of `hypha orient` flag a claim held for over two hours (SPLIT), with the command
  that splits the task into parts.
- A goal and a task need `--criterion`, how anyone can tell they are reached; `hypha add` refuses them without one,
  and `hypha update` keeps one from being cleared. A task that serves no goal, or whose title joins steps with "and",
  "&", "+" or ";", is warned, with the command that fixes it.
- Entries stay short: a body holds at most 1,200 characters, a criterion 240 and each checkpoint note 500; longer
  text is refused with where the rest goes (a file named with `--refs`).
- A task added with `--parent` takes the parent's area unless given one, and a goal, task or hint no longer derives
  from the task its author holds.
- The view stays "stopped" after you stop it: a refresh still on its way no longer turns it to "offline" or
  back to "live".
- `hypha review`, the `ATTENTION` of `hypha orient` and the `NEEDS YOU` of `hypha status` name an open goal whose tasks
  are all settled, to check its criterion and then run `hypha update <goal> --status met`; so does the view.
- `hypha <command> --help` says that an option taking several values is repeated, like `--refs a.rs --refs b.rs`.
- The view shows a change in two lines, when, who and what above the node it touched, and never breaks an id or
  a command across lines; the human shows among the agents only while holding a task.
- The view follows your projects live in the browser, on this machine only: open a project by its folder or create
  one there, and follow what needs you, what each agent works on with its last checkpoint, the knowledge by kind, and
  every change as it happens. An id opens the node with its provenance. The server wants the token it prints,
  answers no other address than `127.0.0.1` and `localhost`, and stops from the page or with Ctrl+C; `--port` picks
  its port.
- `hypha init` in a folder that does not exist fails with `no folder <folder>: create it, or check the path` instead
  of the system's error.
- Hypha is under the MIT licence, in `LICENSE`.
- A command that took effect never answers with an error: the news after its answer is read in the command's own
  write, so a store busy with other calls can no longer fail it afterwards.
- A store that stays busy with other calls for 5 seconds is answered with `<store> stayed busy with other calls for
  5 s, so this call wrote nothing: try again` instead of `database is locked`.
- Commands hold the store for less time, so that many agents at once wait less for each other: opening the store
  writes nothing unless its tables need migrating, and `hypha orient`, `hypha status`, `hypha next` and `hypha add`
  read the graph in a few queries instead of a few per open task or a pass over every node.
- Claims hold when agents race: in a test, five agents call `hypha next --claim` and `hypha conclude` at once, each
  call a process of its own, and claim thirty tasks with none claimed twice; the store stays intact.
- `hypha next` lists the ready tasks best first, also within an area; an area with none ready says how many are
  ready elsewhere and plans nothing. `hypha next --claim` claims the best one in one write, so that two agents never
  get the same task, and answers with the task as `hypha show` shows it and its fence; while the agent holds a live
  claim, or a lapsed one of the same process, which the call renews, it names that one instead.
  `hypha next --task <id>` claims that task, or takes it over: the agent's own claim of another process,
  any claim for the human, a claim whose lease ran out more than 5 minutes ago, or one that went an hour without a
  checkpoint. A node that is no task, a settled task and a blocked one are refused, the last naming its blockers. The
  previous owner hears of the takeover. A refused takeover says when the claim's lease and 5 minutes of grace run out.
- When nothing is ready, `hypha next` says why: no goal, every goal met, goals whose tasks are all settled, tasks
  waiting on claims of others, at most 5 of each. With `--claim` one agent at a time takes the planning lease for 10
  minutes and gets the open goals, questions, untested hypotheses, blocked tasks and claims; the lease is offered
  again only after new goals, questions, findings or hints, and until then `hypha orient` and `hypha status` say
  planning idles and what starts the next round.
- A cut list names a call that shows the rest: `hypha next --count <n>`, or past 10 ready tasks
  `hypha find --kind task --status open`. `hypha status` lists the agents with a claim first and counts the others
  past its budget; the map of `hypha orient` and the new-area warning of `hypha add` count the areas left out.
- While `hypha next --claim` names a claim held by another process acting under the same name, it says how to take it
  over with `hypha next --task <id>`, and `hypha orient` marks that claim.
- `hypha checkpoint` saves what is done, what remains, what was decided and what is unsure for the agent's claimed
  task and renews that task's lease, no other claim's. Another process acting under the same name needs the claim's
  `--fence`.
- `hypha conclude` ends the claimed task as done with its findings (new ones derive from the task and take its area
  and the refs given with `--refs`; existing findings, decisions or summaries given with `--findings` are linked), or
  with `--nothing "<why>"`, whose finding `No result: <why>` asks for no evidence or verification; `--drop` drops it,
  `--release` hands it back open after a checkpoint. The answer names the tasks now ready, the hypotheses the task
  tests and the goals whose tasks are all settled, at most 8 of each. An agent whose claim another took over or freed
  is refused, also without `--task`, which then means the task it lost last, and its notes are kept as a late
  checkpoint. A task the agent concluded or released itself keeps no late checkpoint, and a retried `hypha conclude`
  hears that the agent concluded it already.
- `hypha next --claim`, `hypha checkpoint` and `hypha conclude` on the command line need `HYPHA_AGENT`; the human
  claims as `HYPHA_AGENT=human`.
- `hypha review` lists what needs checking, each with the command that settles it: nodes marked for review, findings
  without evidence, findings of done tasks not verified (their author is told that another agent verifies them, or
  `--test <name>`), findings verified by their author's test, nodes both supported and opposed by nodes that still
  hold, stale claims, hypotheses nothing tests, areas behind their summary and tasks nobody took for a day.
  `hypha orient` counts them under `ATTENTION`.
- `hypha status` shows you the agents with their claims, checkpoints, leases and last calls, your own claims among
  them, who plans, the ready and blocked tasks, what needs you with a command you may run (`hypha update <id>
  --status open` frees a stale claim), whether your hints were delivered, and what changed since your last look.
- `hypha add` records a goal, task, question, hypothesis, finding, decision, hint or summary, with its links: a
  parent, what it derives from, what blocks it, what it blocks, what it supersedes and any other link. While the agent
  holds exactly one claim, the new node derives from that task and takes its area, and the answer says so.
- `hypha add` refuses a node of the same kind whose title has the same words (code `similar`) unless `--distinct` is
  given, and lists weaker matches; the nodes it links to are neither. It warns of a finding without evidence, a new
  area and a missing area. A new summary supersedes the current summary of its area. A question or hint goes to an
  agent, `human` or `all`; to an agent that has not called yet, the answer warns that it waits for its first call and
  names the agents known.
- `hypha update` changes a node's fields, status and links. Title, body and criterion need the `--version` read with
  `hypha show`; a stale one, or one the node does not have yet, is refused with the node as it is now (code
  `conflict`). Findings, decisions, hints and summaries keep their content, and a hypothesis takes its criterion
  once. Refs are added, tags replaced.
- `hypha update --status verified` needs an agent other than the author, or `--test <name>`; `--status retracted`
  needs `--reason`. Superseding or retracting a node marks every node derived from it for review, and the nodes it
  answers, supports or opposes, and names at most 8 of them; `--reviewed` clears the mark. A link that answers an
  open question answers it; unlinking its last answer opens it again.
- `hypha update --status open` or `dropped` frees a claimed task: its owner may, the human may, and anyone may once
  the claim ran out or went an hour without a checkpoint. The owner hears it in its next answer.
- `hypha show` shows a node with its fields, claim, review cause, verification, the reason given for its status
  (such as `--status supported --reason "..."` or a retraction), links in and out by relation, and a task's
  checkpoints with every note in full; `--provenance` traces what it derives from down to the evidence.
- `hypha find` lists the nodes that match words (each also as the start of a longer word) and filters: kind, status,
  area, owner, author, recipient, a linked node, a relation, changes since a number. When no node has every word,
  it lists those with some.
- `hypha hint` sends a hint by the caller, the human unless `HYPHA_AGENT` names someone else, to one agent or all;
  with `--on` a claimed task, to its owner.
- A release build stops at an integer overflow, as the tested build does, instead of going on with a wrong number.
- When `hypha init` fails after creating the store, for example while writing `.hypha/.gitignore`, it removes the
  store again, so that it can run once more.
- `hypha init` creates a project's store in `.hypha/store.db` with the graph's tables, and `.hypha/.gitignore` so
  that git ignores the folder. In a git worktree or a folder inside one it refuses and names the main checkout to run
  it in; below a project it refuses and names the project, so that a project keeps one store.
- Every command run in a git worktree uses the store of the main checkout.
- A store written by a newer hypha is refused with "upgrade hypha"; an older one is migrated when it is opened.
- `hypha orient` briefs an agent: its claims with lease, fence and last checkpoint, the questions asked of it, the
  hints, the open goals and how many of their tasks are settled, what others work on, the ready tasks in order, stale
  claims and nodes marked for review, the project's areas with their summaries, and the store with its concerns. A
  criterion or checkpoint note shows its first line, up to 120 characters, and names `hypha show <id>` for the rest.
  Without `HYPHA_AGENT` on the command line it greets the human and says how an agent names itself.
- `hypha init` also prints how to register Hypha as an MCP server in any harness, in which folder to start it and
  where to name the agent, and the paragraph for the instructions every agent reads.
- Every answer to an agent carries `SINCE YOUR LAST CALL`, at its end and in `hypha orient` after the goals: what
  others changed since its last call, the hints sent to it, also those sent before its first call, and a warning when
  another process acts under the same name; a server that ended does not count. A hint with a body points to it
  with `hypha show <id>`. A task of the agent that another concludes or checkpoints late is named; what does not
  fit in 8 lines is counted in `... and N more: hypha find --since <seq>`. A failed command tells it too, after the
  error's first line, unless its arguments were refused before the store was opened.
- A hint counts as acknowledged once shown, also under `HINTS` in `hypha orient`; `hypha update --status
  acknowledged` is for its recipient alone, and a hint to all is never acknowledged. `HYPHA_AGENT=all` is refused,
  since `all` names every agent.
- A command without `HYPHA_AGENT` acts as the human and hears no news; `hypha status` shows the human's.
- `hypha mcp` serves every command for agents as an MCP tool, with a JSON schema of its parameters. An unknown tool or
  an argument of the wrong type is answered with an error that names the fix.
- `hypha mcp` renews the agent's claims every 5 minutes while it runs. Without `HYPHA_AGENT` it acts under a nickname
  such as `amber-fox-7k2q`.
- `hypha <command> --help` lists the command's parameters.
