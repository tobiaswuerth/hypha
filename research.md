# Research

The papers behind Hypha's design. Each entry says in one sentence what the paper is about, links its DOI, and says
what it decided or backs in Hypha. Every change starts with a search of the literature and adds the papers that shaped
it here, as [AGENTS.md](AGENTS.md) says.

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

**Hypha:** no roles: any agent works, and whoever finds nothing ready takes the planning lease.

### Awareness and coordination in shared workspaces (Dourish and Bellotti, 1992)

People who share a workspace coordinate through awareness of what the others did, gathered from the shared work
rather than from separate messages. [doi:10.1145/143457.143468](https://doi.org/10.1145/143457.143468)

**Hypha:** every answer ends with `SINCE YOUR LAST CALL`, what others changed since the agent last looked, read from
the change log.

### Unprompted coordination through shared memory in LLM agents (Abrahamsson et al., 2026)

LLM agents coordinated through a shared store only when they looked at it again before finishing, and one sentence
telling them to look switched that on and off. [doi:10.48550/arXiv.2611.12412](https://doi.org/10.48550/arXiv.2611.12412)

**Hypha:** backs putting what changed into every answer, so the second look happens without the agent choosing it.

## Claims and concurrency

### Leases: an efficient fault-tolerant mechanism for distributed file cache consistency (Gray and Cheriton, 1989)

A lease is a lock with a time limit that its holder renews, so the lock of a crashed holder frees itself without
anyone detecting the crash. [doi:10.1145/74850.74870](https://doi.org/10.1145/74850.74870)

**Hypha:** a claim is a lease, renewed by every call and the MCP heartbeat; a dead agent's tasks free themselves, with
no server to notice. So is the record of `hypha run`, which beats each second: a run whose watcher died gives its
name up after 30 seconds.

### The Chubby lock service for loosely-coupled distributed systems (Burrows, 2006)

Google's lock service hands out sequencers, numbers that grow with each grant, so a server can refuse a holder whose
lock was lost. (no DOI) [USENIX OSDI 2006](https://www.usenix.org/legacy/event/osdi06/tech/full_papers/burrows/burrows_html/)

**Hypha:** each claim and takeover raises the task's fence, and a write with an older fence is refused, so an agent
that lost its claim cannot overwrite its successor. As Chubby's locks end with their client's session, the planning
lease ends with its MCP session, and a round that recorded nothing goes to the next agent at once.

### On optimistic methods for concurrency control (Kung and Robinson, 1981)

Transactions run without locks and check before they commit that nothing they read changed, which pays off when
conflicts are rare. [doi:10.1145/319566.319567](https://doi.org/10.1145/319566.319567)

**Hypha:** a change of a node's title, body or criterion names the version read, and a stale one is refused with the
node as it is now (`conflict`).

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

### ADaPT: as-needed decomposition and planning with language models (Prasad et al., 2024)

Decomposes a sub-task only when the executor fails at it, recursively, which raised success by up to 28 to 33% over
plan-and-execute. [doi:10.18653/v1/2024.findings-naacl.264](https://doi.org/10.18653/v1/2024.findings-naacl.264)

**Hypha:** a task is split by whoever claims it and finds it too big: it waits on its parts, then is ready again to
check its own criterion.

### LLMs can't plan, but can help planning in LLM-modulo frameworks (Kambhampati et al., 2024)

Argues that LLMs cannot plan or verify plans alone, and pairs them with outside verifiers in a loop.
[doi:10.48550/arXiv.2402.01817](https://doi.org/10.48550/arXiv.2402.01817)

**Hypha:** the planning answer asks for a few broad steps with criteria, which the work and other agents then check,
instead of a long plan up front.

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

**Hypha:** a claim held for over two hours is flagged as possibly too big, with the command that splits it into parts.

## Done is not verified

### Why do multi-agent LLM systems fail? (Cemri et al., 2025)

From 1,600 annotated traces of seven frameworks: fourteen failure modes in three groups, system design, misalignment
between agents, and task verification. [doi:10.48550/arXiv.2503.13657](https://doi.org/10.48550/arXiv.2503.13657)

**Hypha:** a finding counts as verified only when another agent or a named test checks it, and `status` lists those
waiting.

### Large language models cannot self-correct reasoning yet (Huang et al., 2024)

Without outside feedback, LLMs asked to review their own reasoning rarely improve it, and sometimes make it worse.
[doi:10.48550/arXiv.2310.01798](https://doi.org/10.48550/arXiv.2310.01798)

**Hypha:** an author verifies its own finding only with a named test, and `review` flags findings verified that way.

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
needs a finding.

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

**Hypha:** a summary per area stands in for its many nodes, and `review` asks for a new one once 10 nodes pass it.

### Recursively summarizing books with human feedback (Wu et al., 2021)

Summarises long texts as a tree, where summaries of parts are summarised again, which keeps every step small.
[doi:10.48550/arXiv.2109.10862](https://doi.org/10.48550/arXiv.2109.10862)

**Hypha:** areas form a tree with a summary each, so the map in `orient` stays short as the graph grows.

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

**Hypha:** Hypha keeps no instruction file that could go stale: every brief is written anew from its profile and the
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
process with a new brief.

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

**Hypha:** a stuck task asks the human once for every two runs without a result, in one question that says what
happened and what the choices are.

## People in the loop

### Principles of mixed-initiative user interfaces (Horvitz, 1999)

Principles for people and automated agents sharing a task: act when confident, ask when unsure, and let the person
steer. [doi:10.1145/302979.303030](https://doi.org/10.1145/302979.303030)

**Hypha:** agents ask the human with questions, the human steers with hints that reach agents in their next answer,
and `status` lists what needs the human.

### ParallelPilot: supporting coordination and monitoring in parallel AI coding (Long et al., 2026)

Developers who supervise several coding agents at once plan, isolate, log, observe and triage them; a planning view,
a run log and an ambient dashboard raised their throughput by 63% and let them watch one agent more. [doi:10.48550/arXiv.2609.33113](https://doi.org/10.48550/arXiv.2609.33113)

**Hypha:** the web view is that dashboard for agents that share a project: New agent and Stop sit beside each agent's
claims and last checkpoint, and every agent runs in a terminal of its own that the person can step into.

### Will the agent recuse, and will it stop? Measuring LLM-agent compliance with in-band governance signals (Munirathinam, 2026)

Agents asked over their own channels to withdraw complied unevenly, and a halt sent to a running agent stopped as few
as none of them, while a harness that intercepted the loop stopped all of them. [doi:10.48550/arXiv.2606.06460](https://doi.org/10.48550/arXiv.2606.06460)

**Hypha:** `hypha stop` does not ask the agent: the next beat of `hypha run` ends its process, within seconds.

### Protecting browsers from DNS rebinding attacks (Jackson et al., 2007)

Shows how DNS rebinding lets a web page reach servers on the visitor's own machine, and defences such as checking the
Host header. [doi:10.1145/1315245.1315298](https://doi.org/10.1145/1315245.1315298)

**Hypha:** the web view listens on 127.0.0.1, answers only a Host of 127.0.0.1 or localhost with its port, and wants
the token drawn at its start.
