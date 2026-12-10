# web

Serves a live view of projects in the browser, on this machine only: a page, and calls that read and create
projects through `app`.

## Inputs & outputs

- In: the folder `hypha serve` started in, the registry file that lists projects, a port (0 picks a free one), a clock,
  an entropy source and a lister of every process as `fn` pointers (the door shares one list among the trace calls of 2 s); HTTP/1.1 requests on `127.0.0.1`.
- Out: the page of `page/`, built into the binary, and JSON answers; the failure `protocol` when the port cannot be
  bound.

## Core functionality

- `open` binds `127.0.0.1` on the port and draws a token of 32 hex digits; `Web::address` is
  `http://127.0.0.1:<port>/#<token>`, which the binary prints. `Web::serve` answers until a call to `/api/quit`;
  `Web::pulsed` does the same and calls the `beat` of a `Pulse` at
  its interval meanwhile, at least every `LEAST_PULSE` (1 ms), which is how the binary runs the scheduler beside the
  view.
- `parse` reads one request from the bytes received so far: the request line, the headers `Host`, `Authorization`
  and `Content-Length`, and a JSON body of at most `MOST_BYTES` (64 KiB). It waits for more while the request is
  incomplete, and refuses a malformed head, `Transfer-Encoding` or a body past the limit.
- `respond` refuses a `Host` other than `127.0.0.1:<port>` or `localhost:<port>` (403), so that no other site reaches
  the view through DNS rebinding. `GET` serves the files of `PAGES`. `POST` serves the calls of `CALLS` and wants
  `Authorization: Bearer <token>` (401) and a JSON object (400):
  - `/api/hello`: the folder `hypha serve` started in, the version and the listed projects.
  - `/api/look` with `folder`, and optionally the `seq` and `stamp` of the last full answer: when both are still
    those of the project, only `{"unchanged": true, "seq": n}`, else in full with a `stamp` (a hash of the answer
    without the lease times of claims and the planner and with `now` cut to the minute, so a look is full at
    least every minute). The project in or above that folder as JSON (`pictured`, keys in camelCase): its
    nodes (with body, criterion and refs), links, agents, the last checkpoint of each claimed task, the newest changes
    first, the ready tasks best first, the state of each task (`states`: its `name` (`ready`, `running`, `waits`,
    `deadlocked`, `planning`, `stuck`, `moot`, `later`, `review`, `done` or `dropped`) with the `ids` it waits on or is
    deadlocked with, who it runs `by` and the `count` of findings in review or of runs behind a stuck task), the blocked
    tasks with their blockers, what needs the human (each concern with `asking`: false for a finding or mark that a driven
    project does not ask of the human), who plans, the
    live runs (each with the minutes of its role), the recent jobs, the nodes with their `tags` and the drive (whether agents are started, how many, with which command, what the
    scheduler last said) and the `policy`: an array in the order of the policy table, each row a `key` with its `value`,
    its `default`, its `unit` (`count` or `seconds`), its `meaning` and its `least` and `most`. `/api/do` with the verb
    `policy` and the arguments `set` or `reset` (lists of strings) changes it.
  - `/api/show` with `folder` and `id`: what `hypha show <id> --provenance` answers.
  - `/api/open` with `folder`: puts the project on the list of projects (the registry file of `Door`) and gives it what
    your default scheduler setup holds and it has not set, while it has no command (`adopt`); answers the project, the
    list and `took`, what it took or nothing. `/api/forget` takes it off and answers the list.
  - `/api/drive-default`: your default scheduler setup, each setting or null, and `text`, in one line; `default` is
    null while there is none, and a broken file is refused with the fix.
  - `/api/do` with `folder`, `verb` and `arguments`: runs any verb of `VERBS` as the human, through `perform`. An
    argument is a string, a whole number, true or false, or a list of strings; anything else, and an unknown verb,
    is refused with a message that names the fix.
  - `/api/trace` with `folder`, `run` and `from`: the text of `.hypha/runs/<run>.log` from byte `from`, the byte to
    continue from and whether more follows; and `processes`, the processes of the run's command while its job has not
    ended and its run lives (pid, parent, name and the seconds it has run, the command first), else an empty list.
  - `/api/roles` with `folder`: the four roles of the project, and `ignored`, a line for the file of a role that was taken out, which says to delete it. `/api/role` with `folder`, `name` and the fields of a
    role keeps its file; with `reset: true` it drops the file.
  - `/api/templates`: the built-in command templates and those of the file `templates.txt` beside the registry file, as `templates`, a
    list of `name` and `command`, through app `offered`, and `problem`, `null` or the message that names the file, its line and the fix when the
    user's file cannot be read or is malformed (the built-in templates are listed anyway, and the page shows the message).
    The page's select of Setup is built from them, with other for a free command.
  - `/api/arrangement` with `folder`: the layout of the view for that project, as `layout` (the JSON tree the page
    keeps, or null), its `source` (`project`, `default` or `none`) and a `message` that is empty unless a stored file was
    broken: a project's own `.hypha/layout.json` wins, then `layout.json` beside the registry file, else null (the page
    uses its built-in layout). A file that is not JSON or not a tree of splits and groups is passed over with a message
    that names it and what is wrong. `/api/arrangement-keep` with `folder` and `layout` writes the project's file,
    `/api/arrangement-default` with `layout` writes the default, and `/api/arrangement-reset` with `folder` removes the
    project's file and answers like `/api/arrangement`. A layout is accepted when it is `{version: 1, root}` of splits
    (`split` row or column, 2 to 16 children, one positive size for each) and groups (`panels`, an `active` one of them
    and `folded`), every area with a plain `id`, at most 16 deep and 64 areas; anything else is refused with the fix.
    Other keys are kept as they are, such as `hidden`, the panels the page hides.
  - `/api/flow` with `folder`: the flow of the project, for the page's flow tab, which fetches it only while it is open
    (it is no part of `/api/look`). It answers `flow` (`nodes`: `kind`, `id`, `label`, `detail` lines and `limits`;
    `edges`: `from`, `to`, `label`, `order` and `limits`), `stats` (`jobs`; `roles`: `role`, `runs`, `live`, `endings`
    as `result` and `count`, `meanSeconds`, `medianSeconds`; `transitions`, from the role of each job to that of the job that started next: `from`, `to`, `count`,
    `meanGapSeconds`),
    `policy` (as in `/api/look`), `drive` (`on`, `agents`, `runs`, `spent`, `checkSeconds`, `model`) and `playbooks`
    (`name`, `default`, `problem`, `policy` as keys to values, `drive` with `agents`, `runs`, `checkSeconds` and
    `model` or null, `roles` as names; a broken one holds
    only its `problem`, with the line and the fix). A node `id` is `<kind>:<name>` with the kind `state`, `role`, `action`, `effect`
    or `rest`. A limit (`key`, `value`, `unit`, `source`, `editable`, `least`, `most`, `meaning`) bounds a node or an
    edge: edit a `policy` one with `/api/do` and the verb `policy` (`set`), a `drive` one (`agents`, `runs`,
    `check_seconds`) with the verb `drive` (`agents`, `runs`, `check-seconds`), a `role` one (`minutes`) with
    `/api/role`; a `fixed` one (the scheduler's beat, which is what `hypha serve --every` set and 0 without a
    scheduler, the beat of a job, how long a run stays listed, the claim lease) has `editable` false. An edge's `order`
    numbers the attempts of a job's assignment, 1 first (`otherwise` edges carry that of the last attempt of the
    state they leave, and the last one, to the rest where nothing is due, the number after all attempts), and is 0
    elsewhere. `/api/do` with the verb `playbook` and `export`, `apply` or `default` (and
    `replace`) saves, applies and defaults the playbooks of the folder beside the registry file.
    `tests/flowing.json` is what the route answers for the sample project of `tests/contract.rs`, for the page's tests.
  - `/api/quit`: answers, then the view stops.
  A failure answers 422 with its message and code; the folder must be a full path.
- Every reply closes its connection and forbids caching, sniffing, framing, and scripts or styles from elsewhere.
- Each connection is a task on one thread; a request that is not whole after `PATIENCE_SECONDS` (10) is refused.

## The page

- `index.html` loads `main.js`, which starts `app.js` on the window; `app.js` holds the state and the actions,
  `projects.js` the form to open a project and the opening, creating, choosing and forgetting of projects, `api.js` the calls, `draw.js` the
  elements, `lists.js` the projects and the lists of needs, knowledge and activity, `glyphs.js` the nodes, frames and
  wires of the map, `sheet.js` the map's drawing with its pan, zoom and drag, `map.js` the map's choices and where it
  centres, `frame.js` the areas with their tabs and folds and the menu of panels, `bar.js` the controls in the bar, `settings.js` the Settings dialog with the scheduler, your
  default, the roles and the layout, `drag.js` the moving of panels and the resizing, `arrange.js` the
  layout kept on the server, `nodetab.js` the Node tab, `traces.js` the opening, reading and following of traces, `pinning.js` how a trace pane follows its end, `dock.js` the traces, and `model.js` decides from a snapshot what each section shows (`runs.js` what the agents and runs are doing, `detail.js` what the Node tab shows of a node, `rows.js` builds the rows of a trace), and
  `tiles.js` the tree of the layout, `zones.js` where a drop lands, what it covers and how a border moves, `hiding.js`
  which panels hide and where a panel comes back, `stored.js` how a stored layout is read and mended, `folds.js` which
  goals are folded and what the map keeps of its choices, `gather.js` which nodes and arcs the map lays out, `pack.js`
  the packed arrangement and `sight.js` what lies about the view, without the DOM; `events.js` turns the lines of a trace into events and
  `digest.js` the events into milestones, also without it.
  `style.css` holds the colors and the basic elements, `shell.css` the layout of the window, `lists.css` the lists,
  `agents.css` the agents and their colours, `node.css` the Node tab, `board.css` the map, `dock.css` the dock,
  `flow.css` the flow chart; `icon.svg` marks the tab.
- The page is a bar and, under it, panels that tile the window, fill its whole width and height and never scroll as a
  whole, each with its own scroll and `overscroll-behavior: contain`. The bar stays: the projects (a "+" shows the form
  to open or create one), the live status, the cockpit, Panels and Settings. The cockpit (`bar.js`) holds what is used
  while agents run: the scheduler's state as a button whose title and press show what it said last, Start or Pause, the
  agents at once (−, the number, +; a step or a typed number in 1 to 16 is saved at once with `drive --agents` alone,
  and shown at once; a number out of range is not sent and says why), how many are at work of how many are wanted and
  why (`runs.js` decides it: more start when more work is due, the runs of this start are spent, or the extra ones
  finish their job first), the runs spent, and, while no command is set, a button that opens Settings on the
  scheduler. Panels is a menu with a toggle for each panel that hides it or shows it again (the last panel that shows
  cannot be hidden), which says how many are hidden; it closes on a press outside it, when focus leaves it, or on
  Escape, which returns focus to Panels, and a toggle keeps the focus on its item. Hiding the tab in front of an open
  node brings the Node tab forward. Settings (`settings.js`) is a modal `dialog` with a vertical tab list (up and
  down, Home and End walk it) of four sections: Scheduler (template, command, model, runs per start and check seconds,
  saved by Save, and your default: Save as my default sends the form with `save-default`, Use my default asks first
  and sends `use-default`), Roles (each role, and its editor), Layout (Save as default, Reset to the default, Reset to
  the built-in) and Server (Stop, which asks first). It opens on the first field of its section, Escape or × closes
  it and gives the focus back to what opened it, and a first look at a project without a command opens it on the
  scheduler, once. The panels are Needs you, Goals, Agents, Map (with its legend and Tidy on one line over its foot),
  Flow (a tab of the Map's area), Knowledge, Runs, Activity, Node (the node you chose, with its close button; its tab
  shows only while a node is chosen, unless it is alone in its area) and Traces (the dock, folded until the first trace
  opens). Each is an element with the id of its panel (`needs`, `goals`, `workers`, `map`, `flow`, `knowledge`,
  `shifts`, `activity`, `detail`, `traces`) that is moved and never rebuilt; a hidden one waits in the hidden shelf. A
  look that set out before a change was sent is dropped, so that no answer older than the change shows. The
  agents field, left without a change, shows the project's number again. Start and Pause say what they did in one
  short line, a change of the agents says nothing unless refused, and the notice closes on a press. What Settings
  sends is answered in the dialog, under the form of the scheduler or under your default, with the failure when it is
  refused; a command over 4,000 characters is not sent. Settings closes the Panels menu as it opens, opens by itself at
  most once per project for the life of the page, and the Panels menu lists Node only while a node is chosen. The bar
  keeps to one row down to 1024 px: the projects, the live status and the crew line shrink, cut with an ellipsis, and
  the form to open a project stands under the bar, above the notice. The modal dims what lies behind it.
- The layout is a tree that `tiles.js` decides with pure functions: a split (`row` or `column`, with one size for each
  child, the sizes summing to 1) holds two or more areas, and a group holds panels as tabs, the active one and whether
  it is folded; `hidden` lists the panels it hides, in the order of the panels, and is left out when it hides none.
  `usual` is the built-in layout: a rail of Needs you, Goals and Agents, the Map, and the tabs Knowledge, Runs, Activity
  and Node, over the folded Traces. `present` gives the tabs a group shows without the Node while no node is chosen. `move` docks a panel
  into the middle of a group (as a tab), or at an edge of a group or of the window, drops the group it left if that is
  empty, and keeps every split at two areas or more and none inside a split of its own axis; `resize` (in `zones.js`)
  moves the border between the nearest open areas on either side of a splitter only, passing over folded ones, and
  keeps both at their least; a split all of whose groups are folded (`shut`) counts as folded, and a splitter with no
  open area on one side moves nothing; `activate`, `reveal` and `toggled` select a
  tab (`reveal`, in `hiding.js`, also unfolds its group, and shows a hidden panel again) and fold a group; `hide` takes
  a panel out of its group into `hidden`, but never the last that shows. A panel that comes back, shown again or missing from a stored
  layout, joins the group of the nearest of its neighbours in `usual` (its group mates first, then those of the split
  around it, and so on), except Traces, which comes back across the bottom once none of its group mates is left. `parse` reads a stored layout, drops panels it does not know and
  repeats, keeps the hidden ones it knows, places those it lacks so, mends sizes, ids and active panels, and answers
  nothing for a tree that is none; the Drive, Scheduler and Roles panels of earlier versions are dropped. Its tests hold the
  invariants over runs of random moves, folds, hidings and resizes under a fixed seed.
- `frame.js` draws that tree: a split is a flex container, its areas take `flex: size 1 0` (a folded group, its
  heading only; in a row, a narrow strip at its side with its tab titles written down it, its tab list
  `aria-orientation="vertical"`, which scrolls by wheel and keys without a scrollbar so that the strip keeps its
  width; a split all of whose groups are folded takes `flex: 0 1 auto`, only the room its folded groups need, and
  gives the rest to the open areas), the outermost area `flex: 1 1 0` so that it fills the window whatever its panels hold, and a splitter
  stands between them; a group has a tab list (which wraps onto more rows rather than scroll), a fold button and a
  body. An area is
  found by its id and kept, and a panel is put in place only where it is not, so that a move of a panel moves its
  element and a redraw changes only what changed. `drag.js` moves a tab that the pointer carried 5 px: an outline
  shows what the drop covers (half of a group at its edge, a quarter of the window at its edge, a group's whole for a
  tab) and the drop is one `move`; Escape ends the drag. A drag of a splitter changes the `flex-grow` of the nearest open
  area on each side and nothing else (a splitter with none on one side is `aria-disabled` and out of the tab order), at most once for each animation frame, and ends in one `resize`, one redraw of the map
  and one save. The arrow keys on a focused splitter move it by 2 % (10 % with Shift), and a tab list walks with the
  arrow keys (up and down in a strip), Home and End; in a folded group they move the focus only, and a press of a tab
  unfolds its group on it, with its titles across again. A redraw of a group's tabs and fold button gives the focus back
  to the one that had it. A change of layout is never animated.
- The layout is kept on the server: the page asks `/api/arrangement` when it opens a project and saves after each
  drop, resize, fold and tab; a save asked while another is under way is sent once more, last. A stored layout that
  the page cannot read falls back to the built-in one with a message. Reset to the built-in gives the project the
  built-in layout and keeps it as its own. The page asks `/api/drive-default` for your default scheduler setup when
  it opens a project, and says what `/api/open` took from it.
- Needs you lists a question to the human with Answer at once, and a question to all while the project is driven;
  the answer is a decision that the planner takes up in its next round. A stuck task that a planning round left as it
  was is listed as STUCK, with how to split or drop it. `model.js` decides it all from the snapshot.
- The Flow panel draws the answer of `/api/flow` as a chart. `figures.js` words what the chart shows (a limit as a chip
  such as `reviews 2` or `plan 10 min`, a time as `3 min 20 s`, a role's runs and endings, a playbook as what it
  holds), `boxes.js` places the boxes in four columns (states in the order the scheduler tries them, roles, effects,
  actions) with the rests below them, each column ordered by the mean height of its neighbours in the column before,
  and gives every limit a seat inside its box, and `lanes.js` joins them: a state to a role is a numbered curve, a
  write or a call runs right, and an effect returns to the state it causes by a curve that rises above every box and
  comes in from the left, each in a lane of its own; it also draws the arcs of the follows overlay at the right of the
  role boxes. None knows the DOM. `flowchart.js` builds the SVG with `el`-style calls: the wires lie under the boxes, a
  click on a role's name opens its editor in the Roles section of Settings, and a click or Enter on an editable chip opens the editor
  strip under the bar (a fixed chip is greyed and opens none). `flow.js` draws that strip and the playbook bar,
  `flowacts.js` fetches and saves: a policy limit is `/api/do` with `policy` and `set`, the agents, runs and check
  seconds of the scheduler go with `drive`, a role's minutes to `/api/role`, Reset is `policy` with `reset`, and the
  playbook buttons use `playbook`; after each save the flow is fetched again.
- The Flow costs nothing while it is hidden: `/api/flow` is asked for only while its tab shows and the window is
  visible, on the first look after it opens and then at most once in five seconds of the server's time, once more
  after a save, and never twice at the same time. The chart is built again only when the flow changed; the figures of a
  role (runs, times, endings, live runs) are drawn again only when they changed, each in its own group, and the
  follows arcs only when their data or the toggle changed. The live runs come from every look of the project, not from
  the flow. Its only animation is the pulse of a live run by opacity, off for a reader who prefers reduced motion.
- The map is one layered drawing of the whole project, top down, of the tasks and of what hangs between them, every
  node in a row below all that it follows from. A wire runs from the foot of what comes first to the head of what
  follows, with an arrow at the head, so a blocker, a part (the part above its whole), a task that follows a task or a
  finding, and the finding a task left read top down as the dependency they are: task, finding, task is three rows. A
  finding, decision or other note is a node of the layers when a task follows from it or another note does (it stands
  alone, on a dashed wire); the notes that only hang from a node (a finding nobody follows, a question, a tied decision)
  are the dotted leaves below it, and once two of one kind hang from one node they are one stack, `F×3`, that names its
  notes in its hint (ten at most). Each open goal is a frame around its tasks and notes: a rounded box in the colour of
  its state (grey, blue while a task under it runs, green once met, faded once dropped) with its title and `id · state`
  in its header and, in its hint, the count and states of the tasks under it, when it is met and where it starts. A
  sub-goal (a goal that is part of another, as one handed back with `--blocked` is part of the goals of the task it
  blocks) is a frame inside its parent's frame, drawn in any state while a goal above it is open; a closed goal is
  drawn while a goal under it is open, so that an open sub-goal stays inside the frame of its parent, and a closed
  goal on its own is not drawn, nor are its tasks. A goal without tasks
  holds the line `no tasks yet`. A note about a goal itself stands in the top row of its frame, as does any node
  without a wire. A task that is part of no goal, through the tasks it is part of, stands outside every frame: only the human adds
  one, since Hypha places every task and goal of an agent under a goal or task of the human. A wait
  (`blocks`, or a part of a task) between two drawn tasks is a wire, whatever goals they are in; a wait on a goal runs
  from the bottom of its frame, or into its top, at the point of the border nearest the other end, and is laid out as
  waits on each node inside it that draw no wire of their own but pull the waiting node towards them; a wait between a
  goal and a node inside it draws nothing. A wait that closes a loop is left out of the layering only and is still
  drawn, as a wire that runs back up. The rows of one wrapped layer stand closer together than the layers do, and a
  wrapped layer puts the groups that go on below it in its last rows and those that end in it in its first, so that no
  frame stands beside the others for nothing. The work of a layout is counted in units of `meter` in `cells.js`
  (crossing evaluations, rounds of the fit): the sweeps, the transpositions, the rounds and the pull steps stop when
  their units are spent, so a dense plan does fewer of them. Arcs get dummy points, shortest first, until 4 for each
  node are spent, and at most 8 arcs at either end of a node get them; the others pass each row between their ends in a
  gap the placed boxes leave, on one line where a gap between their ends is open in every row, else in each row in the
  gap nearest their line (`dummies.js`).
  The layout of a plan is kept (by plan, and by the nodes, arcs and frames it was made from), so a drag, a zoom and a
  look that changed nothing lay nothing out again; `homes.js` finds the goals the map draws, their nesting and the home
  of every task once for a snapshot. The rows come from a promotion pass over longest-path layers (`rank.js`; a wire
  that would close a loop is dropped), the order in a row from sweeps of the weighted median with transpositions
  (`order.js`, at most 12 sweeps, fewer for a dense plan, as are the rounds and pull steps of `place.js`, so that 500
  tasks with 8 edges each take about 20 ms, and about 40 ms when they stand in 30 nested goals), the places across from a fit of each row to its neighbours that holds the
  order, with a pull to the middle that grows (four steps) while the plan is wider than the map body allows; once the
  boxes and borders stand, the dummy points of each wire are fitted again, those held, to the one place nearest the
  middle between the wire's ends that all its rows allow, so a long wire stands on one line and no pull or border bends
  it (`place.js`), and `layered.js` joins these (it also wraps a row wider than
  the map body into balanced rows). Frames never overlap: `nest.js` gives each goal a left and a right border node in
  every row it spans, the order of each row is sorted goal by goal (the members of a goal next to each other between
  its borders, a goal by the mean of its members, and two sub-goals of one parent that share the row before keep the
  order they have there), a transposition swaps two nodes only within one goal, and the last fit pins all the border
  nodes of one side of a goal to one place, pushed right where a row needs it, so each border is a straight line; the
  rows leave room above for the headers of the goals that start in them and below for the borders of those that end.
  A frame is drawn as the box the layout gave it, grown to hold any member or sub-goal dragged out of it.
  `graph.js` builds the nodes, the frames and the wires from a snapshot, `notes.js` says which notes become nodes and
  which pile up, `shapes.js` how each is drawn and `route.js` the curve of a wire. A wire leaves a box shorter than its row straight down
  to the foot of the row's tallest box, crosses each row it passes straight down through that band, and comes into a
  short box straight from the top of its row's band, so it bends only in the gaps between rows and never through a box. Nothing random enters, so the same
  snapshot is drawn the same, and a task more moves few of the others. The least frame of the map is the size of its
  body, so a small plan is drawn at full size and a large one scales down; Tidy clears the places kept for the nodes so
  that this layout applies again. A drag on a node moves it, a drag on the background or on a frame pans the map, and a
  click on a frame chooses its goal and opens it. A click on a node chooses it and opens it in the Node tab; a second
  click on the chosen node, or a press on the background that travels under 5 px, lets it go; a click while its
  record is on its way counts too, and an answer for a node no longer asked for is dropped. A tab of Goals chooses its goal: its frame is drawn bolder and the map
  centres on it, or on the node it is folded into, at least at full size (a closed goal that the map does not draw
  moves nothing); the goals tabs count
  the running tasks of each goal with those of its sub-goals. The link of the task an agent holds (Agents) centres the
  map on that task and shows it, and unfolds the goals folded around it. Each task shows its state under its id as a short label (`waits on t-1a2b`,
  `deadlocked with t-3c4d`, `waits for planning`, `in review: 2 findings`), in the colour of its state, and the Node
  tab opens with the same label, whose ids lead on to those nodes.
  A title is cut with an ellipsis to 24 characters and to the width of its box, by an estimate of each character's
  width (wide letters, digits and wide scripts take more), and stays whole in the hover text.
- A large map stays quick and can be cut down to what matters, with the controls in its top corner. The − in the
  header of a frame folds its goal into one node, with the goal's title, the count of its tasks, their states in words
  and as a bar in the colours of the states, and the ring and the sign of a run at work on a task inside it; the waits
  and the follows of the tasks inside end at that node, its sub-goals fold with it and its notes merge into it. A
  click on the node, or Enter or the space bar on it, unfolds it. Fold sub-goals folds every sub-goal at once, Unfold all
  unfolds every goal, Focus goal folds every goal beside the chosen one and beside its parents, keeps what is inside it
  and centres the map on it, and Fit shows the whole map. Notes hides the findings, questions and other notes: a task
  that follows a note then follows the node the note came from. Pack goals lays each top goal out on its own
  (`pack.js`) and puts them in rows, in their order, at the width that lets the whole map show at the largest size in
  the shape of its body; waits between two top goals are drawn straight, and a change inside one goal lays out that goal
  alone again. These choices are kept per project in the browser (`hypha.map:<project>`). While no project is open,
  and while one opens until its first look, the map is empty and its buttons are off; Focus goal is off while the
  chosen goal is not on the map (met, dropped or none), and its hover text says to choose an open goal. A pan or a wheel zoom only
  moves the view of the drawing, and a drag moves its node, its wires and its frames in place, so none of them builds an
  element; the map is drawn again only when the view leaves the region drawn about it (the view and one more view on
  each side, `sight.js`) or crosses the scale at which text can be read. Above that scale, 2.5 units of the plan to a
  pixel, where a 12 px label would shrink under 5 px, a node is drawn as its shape and its hover text alone, with no
  text on it and no wire to its dotted notes, and no wire or node is dashed: a browser paints each dash of each long wire, which
  cost a 1,500-task map ten times its paint.
- The Node tab shows what it holds at a glance first and the rest on demand, as `detail.js` decides it from the
  snapshot. A header holds the kind, the id, the state as a chip in the colour of its lane (the status in the colour
  of its tone for a node that is no task) and the title. A list of two columns holds the facts that apply: Done when
  (Reached when for a goal, Holds when for a hypothesis), Area, Held by with the end of its lease, the last Checkpoint,
  Waits on, Stuck on or Deadlocked with with each blocker's title, Review (marked for a re-check, findings in review,
  the troubles of the node), Asked of, Priority, Tags, By, and Refs. Then the body, cut to seven lines behind Show all
  when it is longer than 480 characters or 8 lines; then the links grouped by relation and direction (Part of, Parts,
  Blocked by, Blocks, Derived from, Source of, and so on, a relation it does not know by its name), each group with a
  count and folded past 8; then the History of the node from the changes of the snapshot and the Full record that
  `/api/show` answers, both folded. Every id, in a fact, a ref, the body or a link, opens its node; a ref that is a web
  address (`http` or `https`, in any case) opens in a new tab with no opener, and any other ref reads as a path. A node the snapshot lacks shows its
  record alone, unfolded. Long words and any script wrap, so nothing reaches past the tab.
- Each live run has one colour, from a palette of eight that `model.js` hands out in the order the runs start (a run
  keeps its colour for its life, and a colour that its run left goes to the next run that starts), in `--agent-0` to
  `--agent-7` of `agents.css`, for the light and the dark theme. The Agents panel has a card for each run, oldest first,
  with a colour stripe, its name and role, its task as a link, a thin bar of its minutes with the minutes left, one
  line with the newest milestone of its trace and a state icon: a pulsing dot while it works, an hourglass while it
  waits (it starts or was told to stop), a lock while it is blocked (its task waits on a task that is not settled, or
  its trace ends in "blocked by"), a check or a cross when it ended (a cross when it left the task as it was). An ended
  run fades, and stays only while its trace is open, and not once Follow live runs closed that trace. A task that a
  live run holds is drawn on the map with a ring in its colour and the icon of its run (the colour of a run is only ever a
  stripe, a ring or a border, never the colour that tells a state), and the panes of the dock stand in the
  order of the cards, each with the card in one line in its head and its colour on its border. The icons animate
  `transform` and `opacity` only, not under `prefers-reduced-motion`, and a card or a pane out of view is not rendered
  (`content-visibility`). A task that a live run holds shows no reservation, since the clock of the run ends it first;
  the claim of an agent that nobody drives shows `reserved for 1 h more` or `reservation ran out 5 min ago` with its
  checkpoint.
- A colour means one thing everywhere (map, labels, tags, cards, runs, legend): grey a task not started (ready, or
  waiting for planning), blue one that a live run works on, amber one that waits on another node, red one stuck after
  runs that left no result or deadlocked in a circle of tasks that wait on each other, a failed run ending and what Needs you lists, purple one in review (done, with findings not
  verified yet), green only what is done and verified, a met goal and a verified finding; later is light grey and
  dashed, dropped and moot are faded and struck through, a retracted finding is red and faded. A state also keeps its
  word or its shape (the label under the id, the dash, the strike, the icon), and the colours hold 3:1 against the panel
  in the light and the dark theme, 4.5:1 for the text of a label.
- It polls `/api/look` every second while it is visible, sends the `seq` and `stamp` it last saw and keeps its state
  on an unchanged answer, and moves the time bars of the runs on each look, counting from the view's clock, in place.
  It repaints only what changed: the look is signed without the leases and the change counter that move every second,
  and each section (needs, knowledge, activity, goals, runs, roles, the scheduler, each card, the map, each head of the
  dock) is built again only when the values it shows differ from the values it showed. The browser's local storage
  keeps the project you opened last (`hypha.current`), the places of the nodes of its map (`hypha.places:<project>`),
  what its map folds, hides and packs (`hypha.map:<project>`) and whether to follow live runs (`hypha.follow`);
  forgetting a project removes its two keys of the map. The layout of the panels is kept on the server.
- A trace opens with Trace on a run, as a pane of the dock (at least 360 px wide, the panes side by side, scrolling
  sideways). Each pane polls `/api/trace` from its own offset, again at once while more follows, and holds back a last
  line that has no end yet. It opens as a summary of milestones, which `digest.js` decides from the events of the lines:
  the brief, when the trace echoes it as a text of the user; each call to Hypha (`claimed a task`, `added finding: …`,
  `checkpoint: …`, `concluded: …`, `handed the task back`, `blocked by …`, `dropped the task`), by a tool or by the
  command line; each command with its result, `passed` or `failed with exit code N`; the files it edited, read or
  searched, each run of them folded into one line (`edited 4 files: a.rs, b.rs, c.rs, …`, `read 6 files`, `searched 2
  times`); each error that belongs to no command; and each thought or text of the agent as a row cut to one line (a burst of
  consecutive thoughts is its newest one). The toggle `thinking` is on in a new pane, in both modes, and hides the
  thoughts of that pane when pressed. A line opens its whole content on click. All shows one line for
  each event as before: a call as its name and its first argument, a result as its first line, a text, a thought, or a
  line as it is, each once per line (an event that repeats an earlier one of its line, or a text that a call of its
  line was given, is left out); then "as written" shows every line as it is. A pane holds at most 200 rows, appends
  what comes without drawing the rows before it again, and scrolls once per animation frame for all the lines of a
  read. It follows the end by default and stops only when the reader scrolls up (a wheel, touch, key or scrollbar move that
  leaves the end, told apart from the pane's own scrolls; a wheel turned up, or Arrow Up, Page Up or Home, stops it at
  once, however many frames a smooth scroll then takes, unless the pane is at its top already); then it keeps its place,
  counts what came as "↓ N new" (or offers "↓ follow"), and follows again when the reader scrolls down to within 24 px
  of the end or presses it. While it follows,
  it pins to the end once per frame after every change of its rows or of their size, so trimming at the cap and late row
  heights never end the following. When `/api/trace` also answers `processes` (`pid`, `parent`, `name`,
  `seconds`), the pane lists them as a tree under its head. Close all, in the Traces panel, closes every pane. The toggle Follow live runs in the Agents panel
  keeps a pane open for every live run and closes the panes it opened when their runs end (a pane opened by hand
  stays until closed by hand); turning it off leaves the panes, and the browser remembers it in `hypha.follow`.
- Every element is built from text, never from markup, so that nothing an agent writes runs in the browser.
- Ids, commands and the first line of a change never break across lines; a long command scrolls. The human shows
  among the agents only while holding a task.
- `types.d.ts` gathers the declarations of `types/`: the JSON the page reads (`answers.d.ts`, `flowing.d.ts`), the
  layout (`layout.d.ts`) and the state of the page (`view.d.ts`); `tsc` holds the page and `tests/fixture.json` to it.

## Notes

- The only crate that opens the network, held by `cargo xtask shape`. It reads projects with `app`'s `snapshot` and
  `detail`, which write nothing, so the view never moves an agent's cursor or takes a claim.
- `tests/contract.rs` holds `page/tests/fixture.json` to what `/api/look` answers for a sample project, with its
  folder written as `/home/me/shop`, and `tests/flowing.json` to what `/api/flow` answers for it (outside `page/`, whose formatter would rewrite it);
  `HYPHA_ACCEPT=1` writes the fixtures anew.
- The page's own tests in `page/tests/` run in Node against a fake window (`fake.js`, with `dom.js` to read and press
  the page) and reach every line, branch
  and function of it; `browser.e2e.js` drives the built binary in Chrome or Edge.
- The view keeps nothing between runs but the layouts: `.hypha/layout.json` of a project (written by
  `/api/arrangement-keep`, removed by `/api/arrangement-reset`) and `layout.json` in the home folder of the registry
  file (written by `/api/arrangement-default`), each through `app`. Its token changes with every start.
