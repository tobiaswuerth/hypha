# web

Serves a live view of projects in the browser, on this machine only: a page, and calls that read and create
projects through `app`.

## Inputs & outputs

- In: the folder `hypha serve` started in, the registry file that lists projects, a port (0 picks a free one), a clock,
  an entropy source and a lister of the processes of a process id as `fn` pointers; HTTP/1.1 requests on `127.0.0.1`.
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
  - `/api/look` with `folder`: the project in or above that folder as JSON (`pictured`, keys in camelCase): its
    nodes (with body, criterion and refs), links, agents, the last checkpoint of each claimed task, the newest changes
    first, the ready tasks best first, the state of each task (`states`: its `name` (`ready`, `running`, `waits`, `planning`,
    `stuck`, `moot`, `later`, `review`, `done` or `dropped`) with the `ids` it waits on or is stuck on, who it runs
    `by` and the `count` of findings in review), the blocked tasks with their blockers, what needs the human, who plans, the
    live runs (each with the minutes of its role), the recent jobs, `deciding` (for each open question to the human or
    to all: `question`, the decide `runs` that took it up, the `most` it gets and whether the human left it to them as
    `yours`; the nodes carry their `tags`) and the drive (whether agents are started, how many, with which command, what the
    scheduler last said) and the `policy`: an array in the order of the policy table, each row a `key` with its `value`,
    its `default`, its `unit` (`count` or `seconds`), its `meaning` and its `least` and `most`. `/api/do` with the verb
    `policy` and the arguments `set` or `reset` (lists of strings) changes it.
  - `/api/show` with `folder` and `id`: what `hypha show <id> --provenance` answers.
  - `/api/open` with `folder`: puts the project on the list of projects (the registry file of `Door`); answers the
    project and the list. `/api/forget` takes it off and answers the list.
  - `/api/do` with `folder`, `verb` and `arguments`: runs any verb of `VERBS` as the human, through `perform`. An
    argument is a string, a whole number, true or false, or a list of strings; anything else, and an unknown verb,
    is refused with a message that names the fix.
  - `/api/trace` with `folder`, `run` and `from`: the text of `.hypha/runs/<run>.log` from byte `from`, the byte to
    continue from and whether more follows; and `processes`, the processes of the run's command while its job has not
    ended and its run lives (pid, parent, name and the seconds it has run, the command first), else an empty list.
  - `/api/roles` with `folder`: the six roles of the project. `/api/role` with `folder`, `name` and the fields of a
    role keeps its file; with `reset: true` it drops the file.
  - `/api/templates`: the command templates of the file `templates.txt` beside the registry file, as `templates`, a
    list of `name` and `command`, through app `offered`; a malformed file is refused with its line and the fix.
    The page's select of Setup is built from them, with other for a free command.
  - `/api/flow` with `folder`: the flow of the project, for the page's flow tab, which fetches it only while it is open
    (it is no part of `/api/look`). It answers `flow` (`nodes`: `kind`, `id`, `label`, `detail` lines and `limits`;
    `edges`: `from`, `to`, `label`, `order` and `limits`), `stats` (`jobs`; `roles`: `role`, `runs`, `live`, `endings`
    as `result` and `count`, `meanSeconds`, `medianSeconds`; `transitions`: `from`, `to`, `count`, `meanGapSeconds`),
    `policy` (as in `/api/look`), `drive` (`on`, `agents`, `runs`, `spent`, `checkSeconds`, `model`) and `playbooks`
    (`name`, `default`, `problem`, `policy` as keys to values, `drive` with `agents`, `runs`, `checkSeconds` and
    `model` or null, `roles` as names). A node `id` is `<kind>:<name>` with the kind `state`, `role`, `action`, `effect`
    or `rest`. A limit (`key`, `value`, `unit`, `source`, `editable`, `least`, `most`, `meaning`) bounds a node or an
    edge: edit a `policy` one with `/api/do` and the verb `policy` (`set`), a `drive` one (`agents`, `runs`,
    `check_seconds`) with the verb `drive` (`agents`, `runs`, `check-seconds`), a `role` one (`minutes`) with
    `/api/role`; a `fixed` one (the scheduler's beat, which is what `hypha serve --every` set and 0 without a
    scheduler, the beat of a job, how long a run stays listed, the claim lease) has `editable` false. An edge's `order`
    numbers the attempts of a job's assignment, 1 first (`otherwise` edges carry that of the last attempt of the
    state they leave), and is 0 elsewhere. `/api/do` with the verb `playbook` and `export`, `apply` or `default` (and
    `replace`) saves, applies and defaults the playbooks of the folder beside the registry file.
    `tests/flowing.json` is what the route answers for the sample project of `tests/contract.rs`, for the page's tests.
  - `/api/quit`: answers, then the view stops.
  A failure answers 422 with its message and code; the folder must be a full path.
- Every reply closes its connection and forbids caching, sniffing, framing, and scripts or styles from elsewhere.
- Each connection is a task on one thread; a request that is not whole after `PATIENCE_SECONDS` (10) is refused.

## The page

- `index.html` loads `main.js`, which starts `app.js` on the window; `app.js` holds the state and the actions,
  `api.js` the calls, `draw.js` the elements, `frame.js` the tabs of the side panel, `dock.js` the dock of traces, and `model.js` decides from a snapshot what
  each section shows, without the DOM; `digest.js` turns the lines of a trace into events, also without it.
  `style.css` holds the colors and the basic elements, `shell.css` the layout of the window, `board.css` the map and
  the lists, `dock.css` the dock; `icon.svg` marks the tab.
- The layout is a cockpit that never scrolls as a whole, with five regions that each scroll on their own with
  `overscroll-behavior: contain`: the command bar, with the projects (a "+" shows the form to open or create one),
  the scheduler's state, its agents at once, its runs spent, Start and Pause, the live status and Stop; a rail of 300 px
  on the left with what needs you, the goals and the agents, each a fold; the map in the middle, with its legend and
  Tidy on one line over its foot; a side panel of 360 px on the right, with the tabs Knowledge, Runs, Activity and
  Setup (the scheduler's form and the roles) and, while a node or an id is open, Node, which selects itself and has
  its close button; and the dock. The side panel folds to a strip with one button; below 1100 px it lies over the
  map, and below 760 px everything stacks in one column that scrolls. The scheduler and the roles start closed once
  the project has a command.
- Needs you lists a question to the human with Answer, and, while the project is driven, only once its decide runs
  (`deciding`) left it open, which its line says; a question to all is listed then too. Decide yourself calls `update`
  with `to` set to `all` and the tag `yours` added to the question's tags, which hands it back to the decide runs for
  one more run, and is offered only before that. `model.js` decides it all from the snapshot.
- The map of a goal flows top down: the start at the top, the target at the bottom, a task one row below the last task
  that blocks it, the tasks of a row side by side and ordered by the mean place of the tasks that block them. A step
  with more tasks than fit across the map body wraps into rows, each further row staggered by half a column, and the
  notes of a task hang below it. The least frame of the map is the size of its body, so a small plan is drawn at full
  size and a large one scales down; Tidy clears the places kept for the nodes so that this layout applies again. Each
  task shows its state under its id as a short label (`waits on t-1a2b`, `waits for planning`, `in review: 2
  findings`), in the colour of its state, and the Node tab opens with the same label, whose ids lead on to those nodes.
- It polls `/api/look` every second while it is visible, redraws only when the project changed and moves the time bars
  of the runs on each look, counting from the view's clock. It keeps the folders of the projects you opened, and the
  height of the dock, which panels are folded, and whether the side panel is folded and which of its tabs is
  selected, in the browser's local storage.
- A trace opens with Trace on a run, as a pane of the dock (at least 360 px wide, the panes side by side, scrolling
  sideways). Each pane polls `/api/trace` from its own offset, again at once while more follows, and holds back a last
  line that has no end yet. It shows one line for each event of `digest.js`: a call as its name and its first
  argument, a result as its first line, a text, a thought, or a line as it is, each once per line: an event that repeats
  an earlier one of its line, or a text that a call of its line was given, is left out. "as written" shows every line
  as it is, and a body opens on click. It follows the end while the reader is within 24 px of it and otherwise keeps its
  place and counts what came as "↓ N new". When `/api/trace` also answers `processes` (`pid`, `parent`, `name`,
  `seconds`), the pane lists them as a tree under its head. Close all, beside the handle of the dock, closes every pane. The toggle Follow live runs in the Agents panel
  keeps a pane open for every live run and closes the panes it opened when their runs end (a pane opened by hand
  stays until closed by hand); turning it off leaves the panes, and the browser remembers it in `hypha.follow`.
- Every element is built from text, never from markup, so that nothing an agent writes runs in the browser.
- Ids, commands and the first line of a change never break across lines; a long command scrolls. The human shows
  among the agents only while holding a task.
- `types.d.ts` declares the JSON the page reads; `tsc` holds the page and `tests/fixture.json` to it.

## Notes

- The only crate that opens the network, held by `cargo xtask shape`. It reads projects with `app`'s `snapshot` and
  `detail`, which write nothing, so the view never moves an agent's cursor or takes a claim.
- `tests/contract.rs` holds `page/tests/fixture.json` to what `/api/look` answers for a sample project, with its
  folder written as `/home/me/shop`, and `tests/flowing.json` to what `/api/flow` answers for it (outside `page/`, whose formatter would rewrite it);
  `HYPHA_ACCEPT=1` writes the fixtures anew.
- The page's own tests in `page/tests/` run in Node against a fake window (`fake.js`) and reach every line, branch
  and function of it; `browser.e2e.js` drives the built binary in Chrome or Edge.
- The view keeps nothing between runs, and its token changes with every start.
