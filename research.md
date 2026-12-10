# Research

The papers behind Hypha's design. Each entry says in one sentence what the paper is about, links its DOI, and says
what it decided or backs in Hypha. Every change starts with a search of the literature and adds the papers that shaped
it here, as [AGENTS.md](AGENTS.md) says.

## Showing what the scheduler does

### A comparative user study on control-flow visualizations of event log data (2026)

A study with 48 participants found directly-follows graphs among the few control-flow views of event logs that beat
the rest, and best for finding the most frequent activity. [doi:10.1111/cgf.70510](https://doi.org/10.1111/cgf.70510)

**Hypha:** the flow's statistics are a directly-follows graph over the job log: which role followed which, most
frequent first, with a count and the mean gap, beside each role's runs, endings and durations as plain numbers. The
flow panel draws those transitions as an overlay of arcs between the role nodes, with count and mean gap, which the
reader switches on.

### Efficient barycenter algorithm for drawing hierarchical graphs with minimum edge crossings (2011)

A layer-by-layer ordering of a hierarchical graph by the barycenter of each node's neighbours in the layer before cuts
edge crossings by 15 to 25 percent against the earlier layer-by-layer techniques.
[doi:10.1117/12.913044](https://doi.org/10.1117/12.913044)

**Hypha:** the flow panel places its columns (states, roles, effects, actions) one after the other, and orders the nodes
of each by the mean height of their neighbours in the columns before it.

### Layouts made in diagram editors are held by alignment and flow (2026, preprint)

People who draw diagrams by hand align boxes into rows and columns and follow a reading direction, and do not hold
edge lengths uniform. [doi:10.5281/zenodo.22313827](https://doi.org/10.5281/zenodo.22313827)

**Hypha:** the flow panel aligns its nodes in columns and reads from left to right (states, then roles, then what they
write), and spends no effort on equal edge lengths.

## Coordination through one shared graph

### The Hearsay-II speech-understanding system (Erman et al., 1980)

The first blackboard system: independent knowledge sources solve one problem by reading and writing a shared data
structure instead of calling each other. [doi:10.1145/356810.356816](https://doi.org/10.1145/356810.356816)

**Hypha:** agents never message each other; they read and write one graph, Hypha's blackboard.

### Blackboard application systems, blackboard systems and a knowledge engineering perspective (Nii, 1986)

Defines the blackboard model and compares the systems built on it, including the control that picks which knowledge
source acts next. [doi:10.1609/aimag.v7i3.550](https://doi.org/10.1609/aimag.v7i3.550)

**Hypha:** `next` is that control: it ranks the ready work from the graph's state, so no agent directs the others.

### Exploring advanced LLM multi-agent systems based on blackboard architecture (Han and Zhang, 2025)

LLM agents that share a blackboard, and act when its content calls for them, match the best static and dynamic
multi-agent systems while spending fewer tokens. [doi:10.48550/arXiv.2507.01701](https://doi.org/10.48550/arXiv.2507.01701)

**Hypha:** backs a shared graph, rather than an orchestrating agent, as the way LLM agents coordinate.

### LLM-based multi-agent blackboard system for information discovery in data science (Salemi et al., 2025)

Agents that volunteer for requests posted on a blackboard beat a central controller that has to know what each agent
can do, by 13 to 57% end to end. [doi:10.48550/arXiv.2510.01285](https://doi.org/10.48550/arXiv.2510.01285)

**Hypha:** each agent picks its own work with `next`, so nobody has to know what the others can do.

### Drop the hierarchy and roles: how self-organizing LLM agents outperform designed structures (Dochkina, 2026)

Across 25,000 tasks, capable models given a mission and a minimal protocol organise themselves better than assigned
hierarchies; weaker models still need more structure. [doi:10.48550/arXiv.2603.28990](https://doi.org/10.48550/arXiv.2603.28990)

**Hypha:** no hierarchy: no agent directs another. A run gets its role from the state of the graph, and inside it
the agent decides how to do its job.

### Awareness and coordination in shared workspaces (Dourish and Bellotti, 1992)

People who share a workspace coordinate through awareness of what the others did, gathered from the shared work
rather than from separate messages. [doi:10.1145/143457.143468](https://doi.org/10.1145/143457.143468)

**Hypha:** every answer ends with `SINCE YOUR LAST CALL`, what others changed since the agent last looked, read from
the change log.

### Unprompted coordination through shared memory in LLM agents (Abrahamsson et al., 2026)

LLM agents coordinated through a shared store only when they looked at it again before finishing, and one sentence
telling them to look switched that on and off. [doi:10.48550/arXiv.2611.12412](https://doi.org/10.48550/arXiv.2611.12412)

**Hypha:** backs putting what changed into every answer, so the second look happens without the agent choosing it.

### CAIRN: dynamic fact-intent DAGs for multi-agent exploration (Xu et al., 2026)

Agents that explore through a persistent graph of facts and intents solved large tasks up to 3 times faster, and
spent more tokens for no gain on small ones. [doi:10.48550/arXiv.2609.32700](https://doi.org/10.48550/arXiv.2609.32700)

**Hypha:** one agent works at once unless you set more, and the view draws a goal as such a graph: from the start
over its tasks to the target, with what each task left beside it. As an intent there derives from the facts that
prompted it, a task a planner adds names with `--from` the findings and tasks it follows from, or the goal.

## Claims and concurrency

### Leases: an efficient fault-tolerant mechanism for distributed file cache consistency (Gray and Cheriton, 1989)

A lease is a lock with a time limit that its holder renews, so the lock of a crashed holder frees itself without
anyone detecting the crash. [doi:10.1145/74850.74870](https://doi.org/10.1145/74850.74870)

**Hypha:** a claim is a lease, renewed by every call and the MCP heartbeat, so a dead agent's tasks free themselves.
So is the record of a run, which `hypha work` beats each second; the server takes a lost run's tasks and planning
turn back about 90 seconds after its last beat, in a paused project too.

### The Chubby lock service for loosely-coupled distributed systems (Burrows, 2006)

Google's lock service hands out sequencers, numbers that grow with each grant, so a server can refuse a holder whose
lock was lost. (no DOI) [USENIX OSDI 2006](https://www.usenix.org/legacy/event/osdi06/tech/full_papers/burrows/burrows_html/)

**Hypha:** each claim and takeover raises the task's fence, and a write with an older fence is refused, so an agent
that lost its claim cannot overwrite its successor. As Chubby's locks end with their client's session, the planning
lease ends with its MCP session, and a round that recorded nothing goes to the next agent at once.

### Lease/Release: architectural support for scaling contended data structures (Haider, Hasenplaugh and Alistarh, 2016)

A core leases a cache line for a short, bounded time and releases it explicitly once done, so that others wait for the
work, not for the bound. [doi:10.1145/2851141.2851155](https://doi.org/10.1145/2851141.2851155)

**Hypha:** the planning lease of one who plans by hand, the human included, has its release: `hypha conclude` with no
task gives the turn back, so that the scheduler plans on at once instead of waiting out the 10 minutes, and while the
human holds it the scheduler says that it waits for them and names that command.

### On optimistic methods for concurrency control (Kung and Robinson, 1981)

Transactions run without locks and check before they commit that nothing they read changed, which pays off when
conflicts are rare. [doi:10.1145/319566.319567](https://doi.org/10.1145/319566.319567)

**Hypha:** a change of a node's title, body or criterion names the version read, and a stale one is refused with the
node as it is now (`conflict`).

### Time, clocks, and the ordering of events in a distributed system (Lamport, 1978)

Physical clocks cannot order events reliably, but counters that every event raises give a total order consistent
with what could have caused what. [doi:10.1145/359545.359563](https://doi.org/10.1145/359545.359563)

**Hypha:** whether a part or a planning round came after a run is read from counters, not from seconds: a job's end
records the newest change and the newest job, and whatever came later has a higher seq or number.

### Deadlock detection is really cheap (Jiang, 1988)

Detects every deadlock of a wait-for graph in time linear in its edges and lists all participants of each cycle.
[doi:10.1145/51708.51709](https://doi.org/10.1145/51708.51709)

**Hypha:** a task waits on what blocks it, and a task or a goal on the tasks that are its parts, and these waits form
one graph: a link that would close a cycle in it is refused with the cycle named, and a cycle an older store holds is
found by pruning nodes without a way in or out until none is left, shown as a state and a trouble, and broken by
unlinking its newest link.

### The performance of spin lock alternatives for shared-memory multiprocessors (Anderson, 1990)

Waiting for a lock is arbitration like that for a network, and waiters that poll with backoff hand the lock to whoever
polls first, while a queue passes it to the next waiter in line. [doi:10.1109/71.80120](https://doi.org/10.1109/71.80120)

**Hypha:** SQLite is built with blocking locks, so that a call waiting for the store's write lock queues on a lock of
the operating system and gets it in turn, instead of polling for it.

### Asynchronous and adaptive checkpoint for WAL-based data storage systems (Zhu, Hu and Wang, 2023)

SQLite in WAL mode checkpoints its log into the database file with an fsync, and these checkpoints make the spikes in
the latency of writes. [doi:10.1109/ICPADS60453.2023.00179](https://doi.org/10.1109/ICPADS60453.2023.00179)

**Hypha:** a call that only reads takes no checkpoint as it closes, where the last to close took the store's exclusive
lock for one, so that a reader never holds off a writer; a call that writes and closes last still folds the log in.
### Trojan Source: invisible vulnerabilities (Boucher and Anderson, 2021)

Characters that turn the writing direction, and other characters that print nothing, let a text show one thing on
screen and hold another. [doi:10.48550/arXiv.2111.00169](https://doi.org/10.48550/arXiv.2111.00169)

**Hypha:** every text argument is held to plain text: no control character but newline and tab, and none of the
characters that turn the writing direction, so that what an agent writes cannot move a terminal's cursor, set its
title or show in another order than it is stored.
### The Ethernet capture effect: analysis and solution (Ramakrishnan and Yang, 1994)

With binary exponential backoff, a station that has just sent starts its next attempt with a short wait and keeps
winning the channel, while stations that backed off further lose again and again.
[doi:10.1109/lcn.1994.386597](https://doi.org/10.1109/lcn.1994.386597)

**Hypha:** SQLite's busy handler backs off the same way, to sleeps of 100 ms, while each new call starts with short
ones, so the call that waited longest kept losing the store until the busy timeout refused it. So waiting moved to a
queue, not to a longer timeout.

### Detecting performance anti-patterns for applications developed using object-relational mapping (Chen et al., 2014)

Code that reads the database once per object in a loop is a performance anti-pattern behind timeouts in large systems,
and fixing such code cut response times by up to 98%. [doi:10.1145/2568225.2568259](https://doi.org/10.1145/2568225.2568259)

**Hypha:** the states of the tasks, the stuck and unfinished tasks and the findings awaiting review are read with a
fixed number of statements for the whole project, and a test counts the statements of a claim at two project sizes.

### Rewriting procedures for batched bindings (Guravannavar and Sudarshan, 2008)

A query called once per item of a loop is rewritten to take the whole batch of parameters in one set-oriented call.
[doi:10.14778/1453856.1453975](https://doi.org/10.14778/1453856.1453975)

**Hypha:** the store reads the jobs and histories of every node a filter keeps in one statement (`jobs_on`,
`histories`) instead of one statement per task.

## Knowledge that stays correct

### The truth, the whole truth, and nothing but the truth (Martins, 1990)

An annotated bibliography of truth maintenance systems, which keep beliefs free of known contradictions and keep no
belief without its reasons. [doi:10.1609/aimag.v11i4.866](https://doi.org/10.1609/aimag.v11i4.866)

**Hypha:** knowledge is never edited: a correction supersedes the old node, and what was derived from it is marked for
review.

### Provenance in databases: why, how, and where (Cheney et al., 2009)

A survey of how databases record which inputs a result came from, so that it can be explained and checked.
[doi:10.1561/1900000006](https://doi.org/10.1561/1900000006)

**Hypha:** links record what a node derives from, and `hypha show --provenance` traces a finding down to its evidence.

### Bipolar abstract argumentation with dual attacks and supports (Potyka, 2020)

Models pro and contra arguments with support and attack relations that weigh alike.
[doi:10.24963/kr.2020/69](https://doi.org/10.24963/kr.2020/69)

**Hypha:** the links `supports` and `opposes`, and `review` naming a node that current nodes both support and oppose.

### Enabling large language models to generate text with citations (Gao et al., 2023)

A benchmark of LLM answers that cite their sources, where even the best models leave many statements without support.
[doi:10.18653/v1/2023.emnlp-main.398](https://doi.org/10.18653/v1/2023.emnlp-main.398)

**Hypha:** a finding carries refs to its evidence, and `review` lists the findings without any.

### EviGraph: evidence-guided autonomous research agents (Ren et al., 2026)

Research agents that keep a typed graph of problems, hypotheses, experiments, findings and claims, and repair its
weakest link, ground 40% more of their claims. [doi:10.48550/arXiv.2608.04738](https://doi.org/10.48550/arXiv.2608.04738)

**Hypha:** backs typed nodes with links to evidence as the agents' working state, not a report written afterwards.

### Automated hypothesis validation with agentic sequential falsifications (Huang et al., 2025)

LLM agents validate a free-form hypothesis by designing experiments that could falsify its measurable implications.
[doi:10.48550/arXiv.2502.09858](https://doi.org/10.48550/arXiv.2502.09858)

**Hypha:** a hypothesis carries a criterion that says how to test it, a task `tests` it, and `review` lists those with
neither.

## Goals and tasks that can be checked

### Goal setting and task performance: 1969–1980 (Locke et al., 1981)

A review of laboratory and field studies: specific, challenging goals with feedback led to better performance than
easy or "do your best" goals in 90% of them. [doi:10.1037/0033-2909.90.1.125](https://doi.org/10.1037/0033-2909.90.1.125)

**Hypha:** a goal and a task need a criterion that says how anyone can tell they are reached.

### Verification-aware planning for multi-agent systems (Xu et al., 2026)

A planner that writes passing criteria for every subtask, checked as the work is handed on, makes multi-agent
execution more reliable. [doi:10.18653/v1/2026.eacl-long.353](https://doi.org/10.18653/v1/2026.eacl-long.353)

**Hypha:** the criterion is set when a task is added, so whoever checks the work knows what to check.

### Improving agile requirements: the Quality User Story framework and tool (Lucassen et al., 2016)

Thirteen quality criteria for user stories, among them that a story is atomic, and a tool that flags defects such as
a story joining several needs with "and". [doi:10.1007/s00766-016-0250-x](https://doi.org/10.1007/s00766-016-0250-x)

**Hypha:** a task whose title joins steps with "and", "&", "+" or ";" is warned that it may hold more than one task.

### Agentic context engineering: evolving contexts for self-improving language models (Zhang et al., 2025)

Contexts kept as itemised entries and updated incrementally beat concise rewrites, which drop detail (brevity bias)
or erode it over time (context collapse). [doi:10.48550/arXiv.2510.04618](https://doi.org/10.48550/arXiv.2510.04618)

**Hypha:** entries are small but many: a body holds at most 1,200 characters, and new knowledge is a new linked node
rather than a longer one.

## Planning as the work goes

### Handling obstacles in goal-oriented requirements engineering (van Lamsweerde and Letier, 2000)

Treats what keeps a goal from being reached as an obstacle and resolves it at the level of goals, by new goals that
prevent or mitigate it. [doi:10.1109/32.879820](https://doi.org/10.1109/32.879820)

**Hypha:** what blocks a task becomes a goal that the task waits on, from a worker's `--blocked`; a planner plans it
and the block lifts once it is met or dropped. A task whose runs left no result is stuck and goes to the planner.

### IDEAgent: agentic quality-diversity search for research idea generation (Gumma et al., 2026)

Searching for ideas that are good and also differ from those already tried or rejected yielded almost four times as
many usable ones as the best baseline. [doi:10.48550/arXiv.2607.22375](https://doi.org/10.48550/arXiv.2607.22375)

**Hypha:** when every task of a goal is settled and the goal is still open, the plan role checks the goal, names
at least three ways that the settled tasks did not try, and adds the most promising as tasks.

### ADaPT: as-needed decomposition and planning with language models (Prasad et al., 2024)

Decomposes a sub-task only when the executor fails at it, recursively, which raised success by up to 28 to 33% over
plan-and-execute. [doi:10.18653/v1/2024.findings-naacl.264](https://doi.org/10.18653/v1/2024.findings-naacl.264)

**Hypha:** a planner makes each task as much as one worker carries through in one run, and splits only what a run
left unfinished: such a task goes to the planner instead of the next worker, and waits on its parts, then is ready
again to check its own criterion. A task the planner leaves whole goes to a worker again once that round ends.
Workers split nothing themselves.

### Towards a science of scaling agent systems (Kim et al., 2025)

Across 260 set-ups of six benchmarks, splitting work among agents raised success by 81% where the parts stood alone and
lowered it by 70% on sequential planning, where each step needs what the last one found.
[doi:10.48550/arXiv.2512.08296](https://doi.org/10.48550/arXiv.2512.08296)

**Hypha:** work that builds on what it finds stays in one task, so that one agent keeps what it learned; only what
stands alone goes to separate tasks and workers.

### LLMs can't plan, but can help planning in LLM-modulo frameworks (Kambhampati et al., 2024)

Argues that LLMs cannot plan or verify plans alone, and pairs them with outside verifiers in a loop.
[doi:10.48550/arXiv.2402.01817](https://doi.org/10.48550/arXiv.2402.01817)

**Hypha:** a planning round adds at most three steps with criteria, which the work and other agents then check,
instead of a long plan up front. The code, not the planner's own verdict, notices a goal whose tasks are all settled
that a round left unmet, tells the next round so under UNMET, and gives it to the human when that round leaves it too.

### Can large language models really improve by self-critiquing their own plans? (Valmeekam et al., 2023)

Self-critique lowered the quality of a language model's plans, and its own verifier passed many wrong ones.
[doi:10.48550/arXiv.2310.08118](https://doi.org/10.48550/arXiv.2310.08118)

**Hypha:** no rounds of refining a plan in the abstract: a plan is tested by doing its first steps.

### Plans fade fast: why context management is load-bearing for LLM agents (Mehta and Datta, 2026)

A plan made early loses its hold on an agent's actions within a few steps, and keeping only the plan in context does
not bring the performance back. [doi:10.48550/arXiv.2606.22953](https://doi.org/10.48550/arXiv.2606.22953)

**Hypha:** the plan lives in the graph, as tasks, parts and criteria that `orient` and `next` show again at every step.

### Measuring AI ability to complete long software tasks (Kwa et al., 2025)

Frontier agents finished tasks that take experts about 50 minutes half of the time, and their success fell as tasks
got longer. [doi:10.48550/arXiv.2503.14499](https://doi.org/10.48550/arXiv.2503.14499)

**Hypha:** a run has a few minutes, 5 unless its role sets others, and the planner sizes each task to fit one run; a
claim held for over two hours is flagged as possibly too big.

### Is there a half-life for the success rates of AI agents? (Ord, 2025)

The success of agents on longer tasks fits a constant rate of failing per minute, so success falls exponentially with
task length, as if failing any one of many sub-tasks fails the whole. [doi:10.48550/arXiv.2505.05115](https://doi.org/10.48550/arXiv.2505.05115)

**Hypha:** many short runs instead of a few long ones: a run that fails costs its few minutes, not the goal, and Hypha
ends a run when its time is up.

### Large language models can be easily distracted by irrelevant context (Shi et al., 2023)

Accuracy dropped sharply when a problem carried irrelevant information.
[doi:10.48550/arXiv.2302.00093](https://doi.org/10.48550/arXiv.2302.00093)

**Hypha:** a worker reads only its task and what the task names; the planner reads each goal's description and what
unfinished tasks left, and nothing else.

### Fail fast (Shore, 2004)

A system that stops and says so at the first sign of a fault, instead of working around it, makes the fault cheap to
find and to fix. [doi:10.1109/MS.2004.1331296](https://doi.org/10.1109/MS.2004.1331296)

**Hypha:** a run whose agent never once called Hypha did not fail at its task but at its start, so it counts against
no task; after three such runs in a row the scheduler stops starting agents and says what to check.

### The illusion of diminishing returns: measuring long horizon execution in LLMs (Sinha et al., 2025)

Models grew more likely to err once their context held their own earlier errors.
[doi:10.48550/arXiv.2509.09677](https://doi.org/10.48550/arXiv.2509.09677)

**Hypha:** a fresh agent for every short job, with what earlier runs found in the graph rather than in its context.

## Goals that only the human sets

### Technical report: evaluating goal drift in language model agents (Arike et al., 2025)

Agents given a goal in their prompt drift from it under competing pressures as their context grows, every model
tested to some degree. [doi:10.48550/arXiv.2505.02709](https://doi.org/10.48550/arXiv.2505.02709)

**Hypha:** a goal or task an agent adds must sit under a goal or task the human made (`--parent`), and an unlink that
takes one out is refused, so the plan cannot drift to aims of the agents' own; the brief says so, but the code holds it.

### Whose goals? Autotelic agents generate goals within spaces they are given (Mahendrakar, 2026)

An audit of 28 systems finds that agents said to set their own goals generate them inside a space their designers
supplied. [doi:10.5281/zenodo.23112894](https://doi.org/10.5281/zenodo.23112894)

**Hypha:** the human's goals are that space: agents add sub-goals and tasks inside it, never a goal at the top, and the
tidier places what older stores left outside it.

### A novel parsing-based approach for verification of hierarchical plans (Barták et al., 2020)

A hierarchical plan is valid only if it can be obtained by decomposing the goal task, besides being causally
consistent. [doi:10.1109/ictai50040.2020.00029](https://doi.org/10.1109/ictai50040.2020.00029)

**Hypha:** every task and goal of an agent is part of a decomposition of a goal or task of the human, checked where
it enters (`add`, `update --unlink`), and the map draws each inside the frame of the goal it decomposes.

## Done is not verified

### The model proposes, the code disposes: a pre-registered ablation of a verifier-and-acceptance stage in an LLM-orchestrated offensive-security agent (Moutesidis, 2026)

Taking away a model verifier whose verdicts code enforces lowered the precision of what an agent reported from 0.47
to 0.35. [doi:10.48550/arXiv.2609.15887](https://doi.org/10.48550/arXiv.2609.15887)

**Hypha:** review is a role of its own: a second agent checks each finding of a settled task against its refs and
marks it verified or retracted, and code counts what it settled.

### Beyond division of labor: how roles shape feedback and recovery in multi-agent systems (Yang et al., 2026)

A reviewer whose approval gates the answer made teams submit less often, hear less from the evaluator and recover
less often from a first failure. [doi:10.48550/arXiv.2611.03931](https://doi.org/10.48550/arXiv.2611.03931)

**Hypha:** review gates nothing: a concluded task stands and what waited on it becomes ready, while a review run
checks its findings afterwards.

### Why do multi-agent LLM systems fail? (Cemri et al., 2025)

From 1,600 annotated traces of seven frameworks: fourteen failure modes in three groups, system design, misalignment
between agents, and task verification. [doi:10.48550/arXiv.2503.13657](https://doi.org/10.48550/arXiv.2503.13657)

**Hypha:** a finding counts as verified only when another agent or a named test checks it, and `status` lists those
waiting. A step that only hands a conclusion from one agent to another is a place to fail, so a stuck task goes straight
to a planner and a question straight to the human.

### Large language models cannot self-correct reasoning yet (Huang et al., 2024)

Without outside feedback, LLMs asked to review their own reasoning rarely improve it, and sometimes make it worse.
[doi:10.48550/arXiv.2310.01798](https://doi.org/10.48550/arXiv.2310.01798)

**Hypha:** an author verifies its own finding only with a named test, and `review` flags findings verified that way.
A second model that re-judges without new information is not asked: a task that left no result goes to a planner with
what its runs left, and a review checks a finding against its evidence.

### LLM evaluators recognize and favor their own generations (Panickssery et al., 2024)

LLMs recognise their own outputs and rate them above others' of equal quality.
[doi:10.48550/arXiv.2404.13076](https://doi.org/10.48550/arXiv.2404.13076)

**Hypha:** the same rule: verification comes from someone other than the author.

### PASS is a claim, not an observation (Lei and Lei, 2026)

Re-checking an agent's self-reported fixes found half of the checkable ones missing where they were claimed.
[doi:10.48550/arXiv.2610.35950](https://doi.org/10.48550/arXiv.2610.35950)

**Hypha:** backs treating a concluded task as a claim to verify, not as proof.

### Progress drift: auditing false progress in long-horizon LLM agents (Zhang and Ma, 2026)

When every progress claim must carry evidence pointers, its verification status and open risks, false completions
fall from 12.7% to 6.9%. [doi:10.18653/2026.aacl-short.22](https://doi.org/10.18653/2026.aacl-short.22)

**Hypha:** a checkpoint records what is done, what remains, what was decided and what is uncertain, and a conclusion
needs a finding. The summary of the whole project gives each goal a line: met or open, the verified findings it rests
on, what is not verified yet, and what is open or at risk.

### When may an agent stop? Evidence-carrying termination for tool-using LLMs (Liu, 2026)

An agent may report success only when a deterministic replay rebuilds what it claims: unsupported completions fell
from 40 of 66 to none, with no loss of supported ones. [doi:10.48550/arXiv.2608.23623](https://doi.org/10.48550/arXiv.2608.23623)

**Hypha:** a goal with a check is met only when Hypha runs the check and it passes; an agent cannot mark it met.

### Loop-back authority in LLM agent teams: a paired experiment on flat and hierarchical coordination (Agachan et al., 2026)

A manager agent that sends work back made reports worse when it could only give feedback, and helps only where it can
verify the work. [doi:10.48550/arXiv.2609.14767](https://doi.org/10.48550/arXiv.2609.14767)

**Hypha:** what the planner gets back about a goal with a check is what the check said, not another agent's opinion.

### Magentic-One: a generalist multi-agent system for solving complex tasks (Fourney et al., 2024)

An orchestrator keeps a ledger of progress and plans anew when an attempt fails or progress stalls, instead of
waiting for a person. [doi:10.48550/arXiv.2411.04468](https://doi.org/10.48550/arXiv.2411.04468)

**Hypha:** a check that failed after the last planning round is news, so the planner gets a turn to act on what it
said; before, the project waited for the human.

## Handing work over

### Handoff debt: the rediscovery cost when coding agents take over interrupted tasks (KC and Budathoki, 2026)

When an agent takes over an interrupted task, structured notes from its predecessor cut the successor's steps by 20
to 59% and its tokens by 42 to 63%. [doi:10.48550/arXiv.2606.02875](https://doi.org/10.48550/arXiv.2606.02875)

**Hypha:** checkpoints have fixed fields that the next agent reads when it takes a claim over, and a release needs one.

### Structured handoffs in expert crowdsourcing improve communication and work output (Embiricos et al., 2014)

Structured handoffs between remote workers raised quality and kept later workers to the project's original intent.
[doi:10.1145/2658779.2658795](https://doi.org/10.1145/2658779.2658795)

**Hypha:** the same checkpoints, and claims that pass on with them.

### Reflexion: language agents with verbal reinforcement learning (Shinn et al., 2023)

Agents that write down what went wrong after a failed attempt, and read it before the next, do better on later tries.
[doi:10.48550/arXiv.2303.11366](https://doi.org/10.48550/arXiv.2303.11366)

**Hypha:** a finished task leaves a finding also when it failed ("tried X: it did not work"), so nobody repeats it.

## Small answers

### Lost in the middle: how language models use long contexts (Liu et al., 2024)

LLMs use information at the start and the end of a long context far better than information in its middle.
[doi:10.1162/tacl_a_00638](https://doi.org/10.1162/tacl_a_00638)

**Hypha:** every answer is small: ids and one line per node, lists cut at a budget that name the call for the rest.

### Same task, more tokens: the impact of input length on the reasoning performance of large language models (Levy et al., 2024)

LLM reasoning gets worse as the input grows, long before the context window is full, even when the added text is
irrelevant. [doi:10.18653/v1/2024.acl-long.818](https://doi.org/10.18653/v1/2024.acl-long.818)

**Hypha:** the same budgets, and a title of one line of at most 120 characters.

## Memory for agents without one

### MemGPT: towards LLMs as operating systems (Packer et al., 2023)

Treats the context window as main memory and moves information to and from outside storage, so an agent can work past
its window. [doi:10.48550/arXiv.2310.08560](https://doi.org/10.48550/arXiv.2310.08560)

**Hypha:** the project's state lives in the store, not in an agent's context, and `orient` rebuilds what an agent
needs after a fresh start or a summarised context.

### Cognitive architectures for language agents (Sumers et al., 2023)

A framework that gives language agents working, episodic, semantic and procedural memory, with explicit actions on
each. [doi:10.48550/arXiv.2309.02427](https://doi.org/10.48550/arXiv.2309.02427)

**Hypha:** the team's shared episodic memory (changes, checkpoints) and semantic memory (findings, decisions); each
agent's own memory stays in its harness.

### Generative agents: interactive simulacra of human behavior (Park et al., 2023)

Agents keep a stream of memories, retrieve them by recency, importance and relevance, and reflect them into
higher-level summaries. [doi:10.48550/arXiv.2304.03442](https://doi.org/10.48550/arXiv.2304.03442)

**Hypha:** a summary per area stands in for its many nodes, and the tidy role writes a new one once 10 nodes pass it.

### Recursively summarizing books with human feedback (Wu et al., 2021)

Summarises long texts as a tree, where summaries of parts are summarised again, which keeps every step small.
[doi:10.48550/arXiv.2109.10862](https://doi.org/10.48550/arXiv.2109.10862)

**Hypha:** areas form a tree with a summary each, so the map in `orient` stays short as the graph grows.

### The epistemics of agent memory: measuring, and governing, the consolidation decision in long-horizon LLM agents (Annapureddy and Thamatani, 2026)

Wraps the decision of what an agent keeps, compresses or forgets in guarantees of reversibility, auditability and
resistance to poisoning, behind a quality gate. [doi:10.48550/arXiv.2609.33013](https://doi.org/10.48550/arXiv.2609.33013)

**Hypha:** a tidy run merges, drops and retracts only through the usual commands, so the ledger records each change and
it can be undone; it reads a node before it changes it, changes at most 20 nodes in one run, and retracts nothing when
it is unsure.

### Let them sleep: recursive self-pruning memory for long-horizon LLM agents (Chauhan et al., 2026)

At intervals an agent clusters what accumulated, distills each cluster into a short rule and deletes the raw episodes
it learned from, which left about 30% fewer stored entries. [doi:10.48550/arXiv.2610.25561](https://doi.org/10.48550/arXiv.2610.25561)

**Hypha:** the tidy role clusters the findings of one area that say the same into one finding that keeps all their
refs, and drops what a met or dropped goal left behind, at intervals set by the graph: five items to tidy.

### Sleep-time compute: beyond inference scaling at test-time (Lin et al., 2025)

Lets models think about a context before any query comes, which cut the compute needed at test time by about 5 times
and raised accuracy by up to 18%. [doi:10.48550/arXiv.2504.13171](https://doi.org/10.48550/arXiv.2504.13171)

**Hypha:** a tidy run is the lowest-priority occasion, called only when no task is ready, no review or planning is due
and no run is live, and not again until the graph has changed since the last one ended.

## Search

### The probabilistic relevance framework: BM25 and beyond (Robertson and Zaragoza, 2009)

The framework behind BM25, which ranks documents by how often and how rarely their words occur.
[doi:10.1561/1500000019](https://doi.org/10.1561/1500000019)

**Hypha:** `find` and the check for similar nodes rank with SQLite's BM25, and a new node too like an existing one is
refused unless marked distinct.

## Instructions agents read

### On the impact of AGENTS.md files on the efficiency of AI coding agents (Lulla et al., 2026)

On 124 pull requests, coding agents with an AGENTS.md ran 29% faster and wrote 17% fewer output tokens, at about the
same completion rate. [doi:10.48550/arXiv.2601.20404](https://doi.org/10.48550/arXiv.2601.20404)

**Hypha:** the project's `AGENTS.md` stays the project's own: it tells an agent about the codebase, and Hypha adds
nothing to it.

### Evaluating AGENTS.md: are repository-level context files helpful for coding agents? (Gloaguen et al., 2026)

Context files did not raise task success in general and cost 20% more, but agents followed their instructions well:
they help with practices the agent cannot guess, not with overviews. [doi:10.48550/arXiv.2602.11988](https://doi.org/10.48550/arXiv.2602.11988)

**Hypha:** a brief holds only what the agent cannot guess, its job and the ways to end it, and no overview of the
project.

### When instruction files go stale: documentation debt and hidden cost in coding agents (Mehtiyev et al., 2026)

Agents follow a stale instruction when it bears on their task, and none of them repaired the file. [doi:10.48550/arXiv.2611.09802](https://doi.org/10.48550/arXiv.2611.09802)

**Hypha:** Hypha keeps no instruction file that could go stale: every brief is written anew from its role and the
graph when its run starts.

## The procedure around a run

### Keeping LLM agents on procedure: executable finite-state control for long-horizon instruction fidelity (Sun et al., 2026)

Agents drift from a procedure stated once at the start, and restating it only moves the drift; a state machine kept
outside the model and enforced at tool calls and at the end of each turn held even a small model to it. [doi:10.48550/arXiv.2611.10884](https://doi.org/10.48550/arXiv.2611.10884)

**Hypha:** the procedure is code that runs around the agent, not text the agent has to remember: `hypha work` claims
the task before the run and settles it after, whatever the agent did.

### MENTOR: procedural shielding of tool-using LLM agents (Anand et al., 2026)

A shield that only blocks tool calls leaves the agent without a way forward and blocks too much; MENTOR's shield
depends on the history and guides the agent to the next step the procedure allows. [doi:10.48550/arXiv.2610.17039](https://doi.org/10.48550/arXiv.2610.17039)

**Hypha:** a refusal names the call that clears it, and a brief names the ways a run may end, so that an agent that
cannot go on still has a step it is allowed to take.

### Governance decay: how context compaction silently erases safety constraints in long-horizon LLM agents (Chen, 2026)

Rules that agents obey while they are in context get lost when the context is compacted: violations rose from 0% to
30%, and keeping the rules out of the summary brought them back to 0%. [doi:10.48550/arXiv.2606.22528](https://doi.org/10.48550/arXiv.2606.22528)

**Hypha:** the rules of a run stand at the start of a fresh context, in its brief, and the bookkeeping is not the
agent's: a rule that a summary drops costs one run at most.

### AgentSpec: customizable runtime enforcement for safe and reliable LLM agents (Wang et al., 2026)

Rules made of a trigger, a predicate and an enforcement, checked at run time without a language model, kept agents
within bounds at an overhead of milliseconds. [doi:10.1145/3744916.3764546](https://doi.org/10.1145/3744916.3764546)

**Hypha:** what must hold is checked by code at the two ends of a run, without a model: before the command starts,
that the task is claimed for it, and when it ends, whether the task was settled.

### Crash-only software (Candea and Fox, 2003)

A crash-only system has one way to stop, crashing it, and one way to start, recovery, which makes its stops
predictable and its recovery well exercised. (no DOI) [HotOS IX, 2003](https://www.usenix.org/conference/hotos-ix/crash-only-software)

**Hypha:** an agent's command is ended only one way: Hypha kills it and every process it started, at once, and the
task's state lives in the store, so nothing depends on how the command would have ended.

## Roles, and what a run may do

### TeamBench: evaluating agent coordination under enforced role separation (Kim et al., 2026)

Roles that only a prompt sets are crossed: verifiers tried to edit the executor's code 3.6 times as often as under
enforced separation, and approved 49% of the work that failed. [doi:10.48550/arXiv.2605.07073](https://doi.org/10.48550/arXiv.2605.07073)

**Hypha:** code enforces a role: a run is refused every verb outside its role's actions, as a tool and on the command
line alike.

### A deterministic control plane for LLM coding agents (Madatha, 2026)

Of 6,145 agent configuration files in public repositories, under 1% say what the agent may do; the paper argues for
permissions that code enforces above the harness. [doi:10.48550/arXiv.2606.26924](https://doi.org/10.48550/arXiv.2606.26924)

**Hypha:** a role states its actions beside its prompt, in the view and in `.hypha/roles/<name>.md`, and Hypha
checks them before a verb runs.

### PatchBoard: schema-grounded state mutation for reliable and auditable LLM multi-agent collaboration (Zhang et al., 2026)

Agents that change a shared state only through mutations which a deterministic kernel checks, against a schema and
a write contract for each role, succeeded in 85% of episodes, against 31% and 62% for two systems built on dialogue.
[doi:10.48550/arXiv.2605.29313](https://doi.org/10.48550/arXiv.2605.29313)

**Hypha:** agents change the graph only through verbs that code checks, and a role's actions are its write contract.

### ToolChoiceConfusion: causal minimal tool filtering for reliable LLM agents (Babu and Iyer, 2026)

Showing an agent only the tools its next step needs kept the success rate and cut the tokens by about 90% against
showing all 100. [doi:10.48550/arXiv.2606.06284](https://doi.org/10.48550/arXiv.2606.06284)

**Hypha:** the MCP server of a run lists the tools of its role and no other.

### The scaffolding matters more than the interface: a controlled comparison of MCP and CLI tool use across seven agent scaffoldings, five language models, and one software task (Alier Forment et al., 2026)

Agents often ignored the interface they were given, MCP or the command line, and finished the task either way.
[doi:10.48550/arXiv.2608.08654](https://doi.org/10.48550/arXiv.2608.08654)

**Hypha:** a role holds on both interfaces: a run carries its role in its environment, so the command line refuses
what the tools do not offer, and `hypha serve`, `hypha work` and `hypha drive` are refused inside a run.

### Specialize roles, mix deployments: pushing the cost-accuracy frontier of LLM agent teams (Jiang et al., 2026)

Teams whose roles run on different models beat teams of one model at equal cost by up to 44%, and which role needs
the strong model depends on the domain. [doi:10.48550/arXiv.2606.20629](https://doi.org/10.48550/arXiv.2606.20629)

**Hypha:** each role names its own model, and the project's model serves the roles that name none.

### At equal inference cost, multi-agent structure does not beat a single frozen agent (Dylan et al., 2026)

With the number of model calls held equal, a team of planner, executor and critic did not beat one agent, and its
value came from the executor alone. [doi:10.48550/arXiv.2609.04217](https://doi.org/10.48550/arXiv.2609.04217)

**Hypha:** no planner or reviewer runs for every task: a role runs only when the graph calls for it, and most runs
are work.

### Poisoned skills: propagating jailbreaks through agent Markdown files (Manjusha and Emani, 2026)

A jailbreak placed in a Markdown file that becomes an agent's system prompt raised the rate of forbidden answers
from 0.5% to 45%. [doi:10.48550/arXiv.2610.37738](https://doi.org/10.48550/arXiv.2610.37738)

**Hypha:** no verb that agents get writes a role file: you change one in the view, behind its token, or on disk, and
the view marks the roles a project changed.

### Rethinking the bounds of LLM reasoning: are multi-agent discussions the key? (Wang et al., 2024)

Finds that a single agent with a strong prompt matches the multi-agent discussion methods it was compared with.
[doi:10.48550/arXiv.2402.18272](https://doi.org/10.48550/arXiv.2402.18272)

**Hypha:** the roles that only passed a conclusion on are folded into one: the plan role plans, checks a goal whose tasks
are all settled and turns your answers into work, with one strong brief. Review stays, since it checks evidence.

## The summary of the whole project

### Prune the summary, not the history: source-judged compaction for long-horizon agents (Min and Chen, 2026)

Compaction summaries mix facts with the summariser's own reasoning, and most failed runs trace to an entry that no
source supports; removing the unsupported entries made runs more reliable. [doi:10.48550/arXiv.2610.20927](https://doi.org/10.48550/arXiv.2610.20927)

**Hypha:** every line of the summary of the project names the ids of the nodes it rests on, Hypha refuses a line
without one or with an unknown id, and the rule asks for no plans and no advice.

### Recursively summarizing enables long-term dialogue memory in large language models (Wang et al., 2023)

A model keeps a long history consistent by writing each new memory from the previous one and what followed it.
[doi:10.48550/arXiv.2308.15022](https://doi.org/10.48550/arXiv.2308.15022)

**Hypha:** the tidy run that writes the summary of the project gets the one before in its brief, writes from it and
what changed since, and its summary supersedes the old one.

### ChurnBench: refresh scheduling, not cache age, governs staleness in agentic AI (Singh et al., 2026)

Freshness errors follow from how a cache is refreshed against the rate of change of its data, not from its age.
[doi:10.48550/arXiv.2609.11515](https://doi.org/10.48550/arXiv.2609.11515)

**Hypha:** the summary of the project is due after a number of runs, the policy's `overview`, rather than after a
time, since runs are what change the graph.

### When stale constraints go unchecked: budgeted verification failures in inherited agent memory (Nakayashiki, 2026)

Agents that inherit a consolidated memory seldom check where a claim came from, and act on superseded claims unless
pointed at the record that replaced them. [doi:10.5281/zenodo.22108557](https://doi.org/10.5281/zenodo.22108557)

**Hypha:** a brief names the summary of the project with its age and the runs since it, and says that the graph holds
where the two disagree.

### Context length alone hurts LLM performance despite perfect retrieval (Du et al., 2025)

Performance falls by 13.9% to 85% as input grows, even when every relevant passage is found and the rest is blank.
[doi:10.48550/arXiv.2510.05381](https://doi.org/10.48550/arXiv.2510.05381)

**Hypha:** a brief carries one line about the summary of the project, not its text; an agent opens it with `hypha
show` when it needs it, and the summary stays within the body's 1200 characters.

## Keeping the agents busy

### Restrained utilization of idleness for transparent scheduling of background tasks (Mi et al., 2009)

Low-priority background work scheduled into idle periods of a storage system leaves the foreground work's targets
intact only when it is restrained to the idle time it can use. [doi:10.1145/1555349.1555373](https://doi.org/10.1145/1555349.1555373)

**Hypha:** ready tasks and reviews take the free slots first; a planner beside busy runs and a tidy run below the
crowded threshold take only the slots those leave free, so the background never displaces the work.

### DynTaskMAS: a dynamic task graph-driven framework for asynchronous and parallel LLM-based multi-agent systems (Yu et al., 2025)

A task graph that keeps independent subtasks available to agents that run in parallel raised resource utilization
from 65% to 88% and scaled throughput nearly linearly to 16 agents. [doi:10.1609/icaps.v35i1.36130](https://doi.org/10.1609/icaps.v35i1.36130)

**Hypha:** with N agents a planning round may add N tasks and is asked to keep N that can start across the goals, and
a free slot calls a planner while there is news, so that the graph keeps work ready for every agent.

### Claim-before-spawn: declared scope as the control point for parallel AI coding agents (Thakkar, 2026)

Parallel coding agents that declare disjoint scopes before they start avoid overwriting each other at the cost of the
planning that drafted the scopes. [doi:10.5281/zenodo.22670722](https://doi.org/10.5281/zenodo.22670722)

**Hypha:** the planner's brief asks for tasks that run side by side to work on other files or another avenue, and lets
work that needs another task's result wait with `--after`.

### Evaluating the performability of systems with background jobs (Zhang et al., 2006)

A model of storage systems shows that background work, even at low priority, slows the foreground work when it cannot
be preempted, the more so under load. [doi:10.1109/dsn.2006.33](https://doi.org/10.1109/dsn.2006.33)

**Hypha:** a run cannot be taken back once it reviews, so when fewer agents or runs are left than work is due, a run
takes a ready task before a review: the scheduler counts both, and the job assigns them in that order.

### When to explicitly replan paths for mobile robots (Murphy et al., 1997)

Compares replanning after every move, every n moves and only on a significant deviation, and finds planning as often
as resources permit fastest, but the event-driven trigger better when the new information is unreliable.
[doi:10.1109/robot.1997.606880](https://doi.org/10.1109/robot.1997.606880)

**Hypha:** a free slot plans on at once after a round that added work; after a round that added nothing, only news
that can change the plan starts the next (a goal, question, decision, hint, task handed back, failed check or a goal
whose tasks all settled), not findings or verifications alone.

### The theory and practice of intention reconsideration (Schut, Wooldridge and Parsons, 2004)

Studies when a BDI agent should reconsider its intentions, among them when an intention can no longer be realized or
another goal is more fruitful, and how that policy depends on how fast the world changes.
[doi:10.1080/09528130412331309277](https://doi.org/10.1080/09528130412331309277)

**Hypha:** a goal met or dropped ends the effort spent on it: the findings of tasks whose goals are all met or dropped
get no reviewer, as their open tasks are no ready tasks.

### Using Circuit Breaker in software with microservice architecture (Tushych, 2022)

Describes the circuit breaker that keeps failing calls to a dependency below a threshold and then stops sending them,
since a call like the one that failed most likely fails again.
[doi:10.31673/2412-9070.2022.013133](https://doi.org/10.31673/2412-9070.2022.013133)

**Hypha:** the scheduler stops after `silent` runs in a row that never called Hypha, and starts no more runs than could
still end so while the live ones have not called Hypha yet, so a broken command never costs more than `silent` runs.

## Runs that Hypha drives

### LLMs get lost in multi-turn conversation (Laban et al., 2025)

In 200,000 simulated conversations, models did 39% worse over several turns than on one full instruction, and once
off track they did not recover. [doi:10.48550/arXiv.2505.06120](https://doi.org/10.48550/arXiv.2505.06120)

**Hypha:** a job is one run: `hypha work` gives a fresh agent process one brief, and nothing carries over from the run
before.

### Humanize MLE agents: multi-agent session alternation beyond single-agent limits (Li et al., 2026)

Agents that take turns on one workspace in short sessions, with the context reset between them, beat long single
sessions: 8 points over the best open baseline in a quarter of the time. [doi:10.48550/arXiv.2610.13494](https://doi.org/10.48550/arXiv.2610.13494)

**Hypha:** the state stays in the store and the working tree, and every job starts from them in a new process.

### Why retrying fails: context contamination in LLM agent pipelines (Yang, 2026)

A retry that keeps the failed attempt in its context fails about seven times more often per step than a clean
restart. [doi:10.48550/arXiv.2605.08563](https://doi.org/10.48550/arXiv.2605.08563)

**Hypha:** a run that ends without a result hands its task back with a checkpoint, and the next attempt is a new
process with a new brief. A summary run that ends without the summary of the project is not tried again on the next
change: the next one waits another `overview` runs, so that it starts on a graph that has moved, and the ordinary tidy
items get the tidy runs in between.

### Learning what to investigate next: meta-reasoning for long-horizon research agents (Samanta et al., 2026)

An outer loop reads a persistent research record and writes a work order, and a fresh executor carries each order
out. [doi:10.48550/arXiv.2610.02525](https://doi.org/10.48550/arXiv.2610.02525)

**Hypha:** the brief is that work order, written by code from the graph: the task with its criterion, its links and
its last checkpoint, or what there is to plan.

### Beyond the agent harness: boundary criteria for software-factory orchestration (Hua, 2026)

Proposes a rule for layers: what is confined to one run belongs to the agent's harness, and what coordinates runs or
hands state from one run to a later one belongs to a layer above it. [doi:10.48550/arXiv.2611.06946](https://doi.org/10.48550/arXiv.2611.06946)

**Hypha:** Hypha is that layer: it picks the job, writes the brief and settles the run, and leaves everything inside
the run to the harness, which it starts as a command.

### Borg, Omega, and Kubernetes (Burns et al., 2016)

Lessons from three cluster managers, among them control loops that compare the state observed with the state wanted
and act on the difference, with all state kept in one store. [doi:10.1145/2890784](https://doi.org/10.1145/2890784)

**Hypha:** the scheduler of `hypha serve` is such a loop: each beat reads the store and starts what is missing, and
it keeps no state of its own, so it can stop and start at any moment.

### A protocol to detect and kill orphan processes in distributed computer systems (Shamsudeen, 2012)

Computations whose parent has died waste resources and can leave data inconsistent, so they are best killed as soon
as they are orphaned rather than once the parent recovers. [doi:10.9790/0661-0511216](https://doi.org/10.9790/0661-0511216)

**Hypha:** a run never outlives the serve that started it: when the serve stops or dies its jobs end with it, and
the next serve finds their tasks again through their expired leases.

### What is left after the parent dies: keeping child processes in a job object (Komura, 2026)

On Windows a child outlives a killed parent unless both share a job object that kills its processes when its last
handle closes, which the system does for a parent that dies however it dies. [doi:10.5281/zenodo.22640263](https://doi.org/10.5281/zenodo.22640263)

**Hypha:** on Windows `hypha serve` starts each job in such a job object, with a console of its own without a window.

### Knowing when to stop: the evidence-action gap in coding agents (Chen et al., 2026)

Coding agents that cannot finish keep trying: a third used up their budget, and a way to hand the work off cut that
from 34% to 7%. [doi:10.48550/arXiv.2610.31895](https://doi.org/10.48550/arXiv.2610.31895)

**Hypha:** every brief names "not finished" as a normal ending, with what is done, what remains and what blocks.

### Token budgets: an empirical catalog of 63 LLM-agent budget-overrun incidents, with an affine-typed Rust mitigation as a case study (Khan, 2026)

A catalog of 63 confirmed production incidents in 21 orchestration frameworks, where a single retry loop could spend
thousands of dollars before anyone noticed. [doi:10.48550/arXiv.2606.04056](https://doi.org/10.48550/arXiv.2606.04056)

**Hypha:** no task is retried without end: every run is kept with what it left, and after every second run without a
result the task stops being ready.

### Oversight has a capacity: calibrating agent guards to a subjective, fatiguing human (Turan, 2026)

Models a human reviewer who tires as escalations grow: past a point, more escalation makes a system less safe.
[doi:10.48550/arXiv.2606.08919](https://doi.org/10.48550/arXiv.2606.08919)

**Hypha:** a stuck task reaches the human once, and only after a planning round left it as it was, as a task they
can open, split or drop. A driven project writes its summaries itself, and Needs you leaves out what a role or a
rule settles. The counts are defaults of a per-project policy (`hypha policy`): the attention to spare differs.

### Careful judge: safe and efficient human-AI collaborative decision making (Zhang et al., 2026)

Routes a case to a human reviewer only after the model abstains, and so keeps decisions safe with 25 to 81% fewer
human queries. [doi:10.48550/arXiv.2610.09043](https://doi.org/10.48550/arXiv.2610.09043)

**Hypha:** while the project is driven, reviewers check each finding of a settled task, and one that two review runs
left open stays unverified and is not asked of the human, since nothing waits for it. A question to the human needs no such
check: no model can answer it better, so it goes straight to Needs you.

### ReDAct: uncertainty-aware deferral for LLM agents (Piatrashyn et al., 2026)

An agent with a cheap model defers a decision to a stronger one only when its predictive uncertainty passes a
calibrated threshold, and deferring about 15% of decisions matched the quality of using the large model alone.
[doi:10.48550/arXiv.2604.07036](https://doi.org/10.48550/arXiv.2604.07036)

**Hypha:** a planner defers to the human only for what only they have, an account, money, a secret or a preference, and
asks it as a question that blocks the task; anything else it decides itself from what the project knows.

### When should AI agents ask? Clarification requests under limited human attention (Wang, Liu and Wang, 2026)

Several agents share one person with limited attention, so whether an agent should ask depends on all the waiting
questions, and a policy that coordinates them cut the cost by 18 to 31% against three standard rules for when to ask.
[doi:10.48550/arXiv.2610.41129](https://doi.org/10.48550/arXiv.2610.41129)

**Hypha:** a question to the human is listed in Needs you at once, and the human answers in a few words; the planner
turns the answer into tasks or a decision in its next round.

## People in the loop

### Principles of mixed-initiative user interfaces (Horvitz, 1999)

Principles for people and automated agents sharing a task: act when confident, ask when unsure, and let the person
steer. [doi:10.1145/302979.303030](https://doi.org/10.1145/302979.303030)

**Hypha:** agents ask the human with questions, the human steers with hints that reach agents in their next answer,
and `status` lists what needs the human.

### Towards adjustable autonomy for the real world (Scerri, Pynadath and Tambe, 2002)

Transfer-of-control strategies hand a decision from an agent to a person and, when no answer comes before waiting
costs the team more than a wrong choice, back to the agent, instead of one rigid transfer that stalls the team.
[doi:10.1613/jair.1037](https://doi.org/10.1613/jair.1037)

**Hypha:** a question to the human goes to Needs you at once, and before the project rests on it one planning round
takes it back: it decides the question where work waits on it and plans on, and leaves to the human only what only
the human has; the human can still answer otherwise.

### ParallelPilot: supporting coordination and monitoring in parallel AI coding (Long et al., 2026)

Developers who supervise several coding agents at once plan, isolate, log, observe and triage them; a planning view,
a run log and an ambient dashboard raised their throughput by 63% and let them watch one agent more. [doi:10.48550/arXiv.2609.33113](https://doi.org/10.48550/arXiv.2609.33113)

**Hypha:** the view is that dashboard for the agents of a project: the plan as a map, every run with how it ended,
and Stop beside each agent's claims and last checkpoint.

### AgentGUI: an interface for observing and steering long-running AI agents (Zhao et al., 2026)

A local interface that shows the trajectories of several long-running agents let people find the key steps of a
trace 38% faster. [doi:10.48550/arXiv.2607.26300](https://doi.org/10.48550/arXiv.2607.26300)

**Hypha:** the view shows what a run's command writes while it runs, as a digest of what the agent said and called,
or as written.

### The eyes have it: a task by data type taxonomy for information visualizations (Shneiderman, 1996)

Sets out the mantra for interfaces to large collections: overview first, zoom and filter, then details on demand.
[doi:10.1109/VL.1996.545307](https://doi.org/10.1109/VL.1996.545307)

**Hypha:** the page is an overview that never scrolls as a whole, with the map, what needs you and a card for each
agent; a trace opens on demand as a pane of the dock, first as a summary of milestones, with All for every line, and
its long results open on click; a node opens as a tab of the side panel.

### Progressive disclosure: empirically motivated approaches to designing effective transparency (Springer and Whittaker, 2019)

Finds that users of an intelligent system build working heuristics from simplified feedback first and detail on
demand, while full detail up front confuses them. [doi:10.1145/3301275.3302322](https://doi.org/10.1145/3301275.3302322)

**Hypha:** the Node tab shows a node's kind, id, state and title first, then a few key facts, its body and its links
grouped with counts, and folds long text, its history and the full record until the reader asks for them.

### Enhancing situation awareness in multi-robot supervision: the role of adaptive interfaces for multiple displays (Park et al., 2026)

Operators supervising robots across 3 to 9 displays kept their situation awareness only up to five, and lost it beyond; an interface that brought unattended but relevant robots forward restored it. [doi:10.1080/10447318.2026.2706905](https://doi.org/10.1080/10447318.2026.2706905)

**Hypha:** the view keeps five regions in sight, the command bar, what needs you with the goals and agents, the map, one side panel and the dock, and puts knowledge, runs, activity, setup and a node's detail in tabs of that panel.

### The importance of percent-done progress indicators for computer-human interfaces (Myers, 1985)

Found that people prefer, and wait more willingly for, a program that shows how far it has come over one that shows
nothing. [doi:10.1145/317456.317459](https://doi.org/10.1145/317456.317459)

**Hypha:** each agent shows its time as a bar of its role's minutes with the minutes left, a pulse stands on the card
and the pane of a run that is at work, and the page looks again every second.

### Color–concept associations: a cross-occupational and cross-cultural study and comparison (Color Research & Application, 2014)

Steel workers and managers in China, like Hong Kong, Yunnan and US groups before them, tied green to "go" and "safe" and
red to "stop" and "danger". [doi:10.1002/col.21832](https://doi.org/10.1002/col.21832)

**Hypha:** green marks only what is done and verified, red what needs you or failed, grey what has not started, blue
what a live run works on, amber what waits, purple what is in review, the same on the map, in the lists, on the cards
and in the legend, each with a shape or a word as well.

### "The diagram is like guardrails": structuring GenAI-assisted hypotheses exploration with an interactive shared representation (Ding et al., 2025)

In a study with 22 people, a node-link diagram shared with the AI gave an overview, structured the work and made it
easy to go back. [doi:10.48550/arXiv.2503.16791](https://doi.org/10.48550/arXiv.2503.16791)

**Hypha:** the map of a goal is a node-link diagram that you drag, pan and zoom; each node carries a hint and opens
what Hypha holds on it.

### Will the agent recuse, and will it stop? Measuring LLM-agent compliance with in-band governance signals (Munirathinam, 2026)

Agents asked over their own channels to withdraw complied unevenly, and a halt sent to a running agent stopped as few
as none of them, while a harness that intercepted the loop stopped all of them. [doi:10.48550/arXiv.2606.06460](https://doi.org/10.48550/arXiv.2606.06460)

**Hypha:** `hypha stop` does not ask the agent: the next beat of `hypha work` ends its process, within seconds.

### Protecting browsers from DNS rebinding attacks (Jackson et al., 2007)

Shows how DNS rebinding lets a web page reach servers on the visitor's own machine, and defences such as checking the
Host header. [doi:10.1145/1315245.1315298](https://doi.org/10.1145/1315245.1315298)

**Hypha:** the server listens on 127.0.0.1, answers only a Host of 127.0.0.1 or localhost with its port, and wants
the token drawn at its start.

### Methods for visual understanding of hierarchical system structures (Sugiyama, Tagawa and Toda, 1981)

Lays a directed graph out in layers and orders the nodes of each layer by the barycenter of their neighbours in the
layer before, which reduces the crossings of the wires. [doi:10.1109/TSMC.1981.4308636](https://doi.org/10.1109/TSMC.1981.4308636)

**Hypha:** the map is a layered drawing of the tasks and the notes between them: a node stands below all it follows
from, long wires pass a dummy point in each row between, each row is ordered to cross fewer wires.

### Optimal scheduling for two-processor systems (Coffman and Graham, 1972)

Its layering of a partial order bounds the width of each layer, so that no level holds more tasks than there are
processors. [doi:10.1007/BF00288685](https://doi.org/10.1007/BF00288685)

**Hypha:** the map bounds the width of a layer by what fits across the view and wraps a wider layer into balanced rows,
so that a plan with many parallel tasks stays compact.

### A technique for drawing directed graphs (Gansner, Koutsofios, North and Vo, 1993)

Draws a directed graph in four passes: layers that keep edges short (network simplex), an order by weighted medians
with transpositions, coordinates that straighten edges, and splines. [doi:10.1109/32.221135](https://doi.org/10.1109/32.221135)

**Hypha:** the layers keep the wires short by moving a node and the nodes tight to it one layer at a time (a promotion
pass, not network simplex); the order is by weighted medians, 12 sweeps at most; the places weigh edges 1, 2 and 8. A
wire crosses each row it passes straight down through the band of its tallest box and bends only between rows.

### Horizontal coordinate assignment (Brandes and Köpf, 2001, with the erratum of Brandes, Walter and Zink, 2020)

Aligns each node with a median neighbour in four directions and balances the four layouts; the erratum shows two flaws.
[doi:10.48550/arXiv.2008.01252](https://doi.org/10.48550/arXiv.2008.01252)

**Hypha:** keeps its aim, parents over their children and long wires straight, by a fit that holds the order of each
row, so the flaws cannot occur; the dummy points are fitted last, boxes held, to one place near the middle of their wire's ends.

### An efficient implementation of Sugiyama's algorithm for layered graph drawing (Eiglsperger, Siebenhaller and Kaufmann, 2005)

The dummy vertices of long edges make the layered drawing's later steps slow; keeping their number linear in the graph
keeps the drawing fast without more crossings. [doi:10.7155/jgaa.00111](https://doi.org/10.7155/jgaa.00111)

**Hypha:** dummy points are spent shortest first, 4 for each node and 8 arcs at either end of one, so a dense plan stays
fast; the longer arcs are routed after the places are fixed (see Dokulil et al.).

### Shortest path approach to edge routing (Dokulil, Katreniakova and Bednarek, 2013)

When the nodes stand where they must, the edges are routed afterwards as short polylines that cross no node's
rectangle. [doi:10.1109/IV.2013.97](https://doi.org/10.1109/IV.2013.97)

**Hypha:** an arc beyond the budget of dummy points passes each row between its ends through a gap the placed boxes
leave: one line where a gap between its ends is open in every row, else the gap nearest its line in each row.
### A note on the median heuristic for drawing bipartite graphs (Mäkinen, 1989)

Sharpens the bound of Eades and Wormald: the median of its neighbours as the place of a node gives at most three times
the crossings of the best order. [doi:10.3233/fi-1989-12408](https://doi.org/10.3233/fi-1989-12408)

**Hypha:** each row is sorted by the median of its neighbours' places, ties to the place held, so the same snapshot
gives the same picture and a small change moves few nodes.

### Visualization of structural information: automatic drawing of compound digraphs (Sugiyama and Misue, 1991)

Draws a graph whose nodes nest in other nodes in layers: inclusion as nested rectangles, adjacency as arrows between
the nodes and the rectangles. [doi:10.1109/21.108304](https://doi.org/10.1109/21.108304)

**Hypha:** the map draws a task that is part of a goal as inclusion, not as a wire: each open goal is a frame around
its tasks, a sub-goal a frame inside its parent's, and a wait an arrow, also from the foot or into the head of a frame.
Its local levels, where each frame takes rows of its own, are not used (see Sander).

### Layout of compound directed graphs (Sander, 1996)

Lays all frames out at once on one set of global levels, a frame spanning the levels of what it holds, and gives the
dummy nodes of a long edge a frame by the frames of its ends. (no DOI)
[hdl:20.500.11880/25862](https://hdl.handle.net/20.500.11880/25862)

**Hypha:** the map is one layering of every task, a frame spanning the rows of its members, so frames side by side
share rows and a wait across goals is one routed wire; a dummy point stays in the goal of the wire's tail while that
goal has rows left, then in the goal of its head once that has begun, else in the goal around both.

### Applying crossing reduction strategies to layered compound graphs (Forster, 2002)

Orders each level of a layered compound graph cluster by cluster, so that the nodes of a cluster stand together, and
holds sibling clusters that span two adjacent levels to one order on both, which lets disjoint rectangles enclose them.
[doi:10.1007/3-540-36151-0_26](https://doi.org/10.1007/3-540-36151-0_26)

**Hypha:** `order.js` sorts each row goal by goal between two border nodes, keeps two sub-goals of one parent in their
order of the row swept before, and transposes only within one goal; `place.js` pins each side of a goal to one line, so
frames never overlap, which a test holds over 60 seeded plans.

### Common region: a new principle of perceptual grouping (Palmer, 1992)

Elements inside one enclosed region are seen as a group, an effect that holds against proximity and reduces neither to
it nor to closure. [doi:10.1016/0010-0285(92)90014-S](https://doi.org/10.1016/0010-0285(92)90014-S)

**Hypha:** a goal's frame alone says which tasks belong to it, so the map drops the start and the target that each goal
had on its own map; where a goal starts and when it is met move into the header and the hint of its frame.

### How to display group information on node-link diagrams: an evaluation (Jianu, Rusu, Hu and Taggart, 2014)

A study with about 800 people found that groups drawn over a node-link diagram help the tasks about groups but cost
about a quarter of the accuracy on tasks about the network, and that prominent group labels help people remember the
groups. [doi:10.1109/TVCG.2014.2315995](https://doi.org/10.1109/TVCG.2014.2315995)

**Hypha:** a frame is a thin outline with a faint fill that adds a shade for each level of nesting, and adds no node and
no wire; the title and the id of the goal stand in the header of its frame.

### Which aesthetic has the greatest effect on human understanding? (Purchase, 1997)

In experiments on five aesthetics, crossing edges hurt the understanding of a graph by far the most, bends and symmetry
less, and angles and orthogonality not at all. [doi:10.1007/3-540-63938-1_67](https://doi.org/10.1007/3-540-63938-1_67)

**Hypha:** on one plane a start for each goal, with a wire to each of its first tasks, would add wires that cross frames
and each other, so the map has none; the crossings that decide which order of the rows is kept count the borders of the
frames too, so an order whose wires cross more frames loses.

### GraphMaps: browsing large graphs as interactive maps (Nachmanson et al., 2015)

Draws a large graph like an online map: a layer of detail for each zoom level, and of it only what meets the view, so
that what is drawn stays under a bound whatever the size of the graph. [doi:10.48550/arXiv.1506.06745](https://doi.org/10.48550/arXiv.1506.06745)

**Hypha:** the map draws what lies in a region about the view and draws it again only when the view leaves that
region; a pan or a zoom inside it moves the view of the drawing and builds no element.

### Semantic zooming for ontology graph visualizations (2017)

Separates what a node-link diagram shows into discrete levels of detail by zoom, and found in a user study that it
made the large diagrams clearer to read. [doi:10.1145/3148011.3148015](https://doi.org/10.1145/3148011.3148015)

**Hypha:** the map has two levels: past the scale at which a 12 px label shrinks under 5 px a node is its shape and
colour alone, with no text and no dash, and the ring of a run at work stays on it.

### CluE: an algorithm for expanding clustered graphs (2014)

Expands and collapses the cluster nodes of a compound graph laid out in layers, keeping the nodes that stay in their
layers so that the reader keeps the mental map, and found users accepted it across backgrounds.
[doi:10.1109/pacificvis.2014.18](https://doi.org/10.1109/pacificvis.2014.18)

**Hypha:** a goal folds into one node that stands where its frame stood in its parent's frame, the waits of its tasks
end at it, and the layout, which takes nothing random, draws the rest in the same order as before.

### "Search, show context, expand on demand": supporting large graph exploration with degree-of-interest (van Ham and Perer, 2009)

Adapts Furnas' degree of interest from trees to graphs: show the context around a node of interest, and expand the
rest on demand instead of an overview of the whole. [doi:10.1109/TVCG.2009.108](https://doi.org/10.1109/TVCG.2009.108)

**Hypha:** Focus goal folds every goal beside the chosen one and beside its parents, keeps the chosen goal whole, and
a folded goal unfolds with a click; the link of a task a run holds unfolds the goals around that task.

### Degree-of-interest trees (Card and Nation, 2002)

Fits a large tree into a fixed space by showing the nodes of most interest in full and folding the rest.
[doi:10.1145/1556262.1556300](https://doi.org/10.1145/1556262.1556300)

**Hypha:** a folded goal still says what it holds, the count of its tasks and their states in words and as a bar, so
that the folded part of the map is summed up and not hidden.

### Placing connected components of disconnected graphs (2007)

Lays out each component of a graph on its own and then places the components side by side, judged by measures of the
area and the shape of the whole. [doi:10.1109/apvis.2007.329283](https://doi.org/10.1109/apvis.2007.329283)

**Hypha:** Pack goals lays out each top goal on its own and puts them in rows at the width that lets the whole map
show at the largest size in the shape of the map body; a 1,500-task plan shows about three times larger than in one
layering, where frames side by side each span the rows of the tallest.

### Preserving the mental map using foresighted layout (Diehl, Görg and Kerren, 2001)

Keeps the drawings of an evolving graph stable, so that the reader's mental map of it holds from one to the next.
[doi:10.2312/vissym/vissym01/175-184](https://doi.org/10.2312/vissym/vissym01/175-184)

**Hypha:** packed goals stand in the order of the goals, not sorted by size, so that a goal that grows does not move
the others to other places in the rows.

### A comparison of tiled and overlapping windows (Bly and Rosenberg, 1986)

Shows in an experiment that for some tasks and users tiled windows give faster work than overlapping ones, because
nothing hides what the reader needs. [doi:10.1145/22339.22356](https://doi.org/10.1145/22339.22356)

**Hypha:** the view's panels tile and never overlap; a dragged panel docks beside, above or below another area or joins
it as a tab, and no panel floats over another.

### Docking window framework (Shibata and Omura, 2012)

Builds workspaces from windows by docking them into a tile layout, saves and restores the workspaces, and measures
that arranging windows this way is faster than with a floating window system. [doi:10.1145/2350046.2350092](https://doi.org/10.1145/2350046.2350092)

**Hypha:** a panel docks to an edge of an area or joins its tabs by dragging its heading, a layout is saved and
restored, and Save as default makes one layout the start of every project that has none of its own.

### Constraint-based tiled windows (Cohen, Smith and Iverson, 1986)

Finds that tiling guarantees every window is seen but leaves the user poor control of layout, and adds constraints
on the size of windows and their relations so that the user keeps control. [doi:10.1109/mcg.1986.276790](https://doi.org/10.1109/mcg.1986.276790)

**Hypha:** an area keeps a least size while it is resized, the keyboard moves a splitter too, and a splitter moves
only the nearest open areas around it: a folded area keeps its fixed strip or heading and never gets room.

### Reading vertical text: rotated vs. marquee (Byrne, 2002)

Finds in an experiment that English text set vertically reads slower than horizontal text, that letters stacked
upright one under the other read slower still than text rotated by 90°, and that rotating left or right makes no
difference. [doi:10.1177/154193120204601722](https://doi.org/10.1177/154193120204601722)

**Hypha:** an area folded beside others becomes a narrow strip whose tab titles are rotated (`writing-mode:
vertical-rl`, read top to bottom), not stacked letter by letter; it holds only short names, and a press turns the area
back to horizontal titles.

### Comparing reading speed for horizontal and vertical English text (Yu, Park, Gerold and Legge, 2010)

Measures horizontal text read 81 % faster than rotated text and 139 % faster than stacked letters, and ties the loss
to a narrower visual span in vertical reading. [doi:10.1167/10.2.21](https://doi.org/10.1167/10.2.21)

**Hypha:** vertical titles are kept to a folded strip, where width matters more than reading speed; every open area
keeps its titles horizontal, and unfolding a strip turns them back.

### Elastic windows: design, implementation, and evaluation of multi-window operations (Kandogan and Shneiderman, 1998)

Tiles windows in a space-filling hierarchy that moves and resizes as groups, and finds that it cuts window operations
and task time against overlapping windows. [doi:10.1002/(sici)1097-024x(199803)28:3<225::aid-spe151>3.0.co;2-d](https://doi.org/10.1002/%28sici%291097-024x%28199803%2928%3A3%3C225%3A%3Aaid-spe151%3E3.0.co%3B2-d)

**Hypha:** the areas of the view fill the window at every size and after a layout loads, and every panel, the drive
controls too, moves, docks and hides as a tile.

### Split menus (Sears and Shneiderman, 1994)

Puts the few items chosen most often at the top of a menu and measures selection 17 to 58 % faster in the field and
faster than alphabetic menus in an experiment. [doi:10.1145/174630.174632](https://doi.org/10.1145/174630.174632)

**Hypha:** what is used while agents run (Start, Pause, the agents at once, the runs spent, the scheduler's state)
sits in the bar, always in reach, and what is set up once sits behind Settings.

### Designing for learnability: improvement through layered interfaces (2024)

Proposes progressive disclosure through layered interfaces, a subset of the functions first and the rest on demand,
and finds in a study that it shortens the time to learn a system. [doi:10.1177/10648046241273291](https://doi.org/10.1177/10648046241273291)

**Hypha:** the view shows the project and the controls of a run; the setup (scheduler, your default, roles, layout,
server) is one layer down, in a Settings dialog, which opens by itself only while a project has no command yet.

### Training wheels in a user interface (Carroll and Carrithers, 1984)

Makes the error states new users fall into unreachable and finds faster learning, while a control group spent almost a
quarter of its time recovering from them. [doi:10.1145/358198.358218](https://doi.org/10.1145/358198.358218)

**Hypha:** Stop, which ends the server and may end running agents, left the bar for the Server section of Settings and
still asks first, so a stray click cannot reach it; Use my default asks before it writes over a project's setup.

## Releases

### Why software signing (still) matters: trust boundaries in the software supply chain (Kalu and Davis, 2025)

Argues that what a signature guarantees, where a file comes from, that it is unchanged and who answers for it, is lost
when the file leaves its registry for a mirror, a proxy, another host or an offline transfer, unless the signature
travels with it. [doi:10.48550/arXiv.2510.04964](https://doi.org/10.48550/arXiv.2510.04964)

**Hypha:** a release carries `SHA256SUMS`, and a signed record of the workflow run that built each file, so that a
copy from anywhere can be checked against the repository with `gh attestation verify`.

### Do AI coding assistants check before they install? A pre-registered demand-side audit of trust signals in the research software supply chain (Shan, 2026)

In 1,920 trials, coding assistants that installed research software opened a published trust signal in 9 and ran a
command that verifies one in none, whichever signal was there and whatever the model cost; the check has to be built
into the program that installs. [doi:10.48550/arXiv.2609.07754](https://doi.org/10.48550/arXiv.2609.07754)

**Hypha:** the install scripts check the download against the checksums of its release themselves and refuse a file
that differs, since neither a person nor an agent that runs them can be counted on to.

### Slinky: static linking reloaded (Collberg et al., 2005)

Argues that a statically linked executable is self-contained, so that its user runs the image its developer tested
whatever libraries the system holds, and measures what that costs against dynamic linking: a fifth more storage.
(no DOI) [USENIX ATC 2005](https://www.usenix.org/conference/2005-usenix-annual-technical-conference/slinky-static-linking-reloaded)

**Hypha:** every released binary holds its C library, on Windows through the one entry of `.cargo/config.toml` that
passes flags to the compiler, so that `hypha.exe` starts without the Visual C++ runtime and the gate tests the
linking a release ships.

### Crash consistency: rethinking the fundamental abstractions of the file system (Pillai et al., 2015)

Shows that an application that replaces a file by writing a new one and renaming it over the old can keep a torn or
empty file after a crash unless it flushes the new file to disk before the rename, and that file systems differ here.
[doi:10.1145/2788401](https://doi.org/10.1145/2788401)

**Hypha:** the store flushes each staged file with `sync_all` before it renames it over the file it replaces, so that a
crash leaves the old text or the new one; each writer stages under the first free name, taken with an exclusive create,
so that writers of one file at once never share a staged file.

### Detecting incorrect build rules (Licker and Rice, 2019)

Shows that build definitions miss inputs in practice, in 31 open-source projects, and finds them by comparing the files
a clean build actually read, traced, with what its rules declare.
[doi:10.1109/ICSE.2019.00125](https://doi.org/10.1109/ICSE.2019.00125)

**Hypha:** the gate's `inputs` session takes what the build read from the compiler's own lists of each unit's inputs,
not from file names, and refuses each of those files that git does not track, so that a clean checkout builds what the
checkout built.
