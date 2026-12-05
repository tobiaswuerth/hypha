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
    first, the ready tasks best first, the blocked tasks with their blockers, what needs the human, who plans, the
    live runs, the recent jobs and the drive (whether agents are started, how many, with which command, what the
    scheduler last said).
  - `/api/show` with `folder` and `id`: what `hypha show <id> --provenance` answers.
  - `/api/open` with `folder`: puts the project on the list of projects (the registry file of `Door`); answers the
    project and the list. `/api/forget` takes it off and answers the list.
  - `/api/do` with `folder`, `verb` and `arguments`: runs any verb of `VERBS` as the human, through `perform`. An
    argument is a string, a whole number, true or false, or a list of strings; anything else, and an unknown verb,
    is refused with a message that names the fix.
  - `/api/trace` with `folder`, `run` and `from`: the text of `.hypha/runs/<run>.log` from byte `from`, the byte to
    continue from and whether more follows; and `processes`, the processes of the run's command while its job has not
    ended and its run lives (pid, parent, name and the seconds it has run, the command first), else an empty list.
  - `/api/roles` with `folder`: the four roles of the project. `/api/role` with `folder`, `name` and the fields of a
    role keeps its file; with `reset: true` it drops the file.
  - `/api/quit`: answers, then the view stops.
  A failure answers 422 with its message and code; the folder must be a full path.
- Every reply closes its connection and forbids caching, sniffing, framing, and scripts or styles from elsewhere.
- Each connection is a task on one thread; a request that is not whole after `PATIENCE_SECONDS` (10) is refused.

## The page

- `index.html` loads `main.js`, which starts `app.js` on the window; `app.js` holds the state and the actions,
  `api.js` the calls, `draw.js` the elements, and `model.js` decides from a snapshot what each section shows, without
  the DOM. `style.css` and `board.css` style it, `icon.svg` marks its tab.
- It polls `/api/look` every 2 s while it is visible and redraws only when the project changed, or each minute for
  the times it shows, which it counts from the view's clock. It keeps the folders of the projects you opened in the
  browser's local storage.
- Every element is built from text, never from markup, so that nothing an agent writes runs in the browser.
- Ids, commands and the first line of a change never break across lines; a long command scrolls. The human shows
  among the agents only while holding a task.
- `types.d.ts` declares the JSON the page reads; `tsc` holds the page and `tests/fixture.json` to it.

## Notes

- The only crate that opens the network, held by `cargo xtask shape`. It reads projects with `app`'s `snapshot` and
  `detail`, which write nothing, so the view never moves an agent's cursor or takes a claim.
- `tests/contract.rs` holds `page/tests/fixture.json` to what `/api/look` answers for a sample project, with its
  folder written as `/home/me/shop`; `HYPHA_ACCEPT=1` writes the fixture anew.
- The page's own tests in `page/tests/` run in Node against a fake window (`fake.js`) and reach every line, branch
  and function of it; `browser.e2e.js` drives the built binary in Chrome or Edge.
- The view keeps nothing between runs, and its token changes with every start.
