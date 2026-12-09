use crate::profiles::Profile;

pub const REVIEW: Profile = Profile {
    name: "review",
    summary: "Checks the findings of other runs against their evidence",
    when: "a finding of a settled task is not verified yet, and fewer review runs than the policy allows (reviews) left \
     it open; each such task gets a run of its own",
    doing: "reviews",
    heading: "WHAT TO REVIEW",
    rules: &[
        "Check each finding yourself: open its refs, read the files, run the test or command that shows it. Its \
         author's word is no evidence.",
        "It holds: hypha update <finding> --status verified.",
        "It does not hold: hypha update <finding> --status retracted --reason \"<what you saw instead>\".",
        "Change no file of the project, and do none of the work yourself: a planner reads what you retract.",
    ],
    endings: &["reviewed: stop once every finding above is verified or retracted"],
    actions: &["show", "find", "update"],
    adds: false,
};

pub const TIDY: Profile = Profile {
    name: "tidy",
    summary: "Merges duplicate findings, drops moot tasks, settles contradictions, re-checks marked nodes and writes the \
              summaries that areas are behind with when the graph gets messy",
    when: "the graph holds as many items to tidy as the policy asks (tidy_at), an agent is free beyond all other work \
     and the graph changed since the last tidy run; with twice that many items, or an area twice the summary threshold behind its summary, \
     also while other runs live or tasks are ready, but never beside another tidy run",
    doing: "tidies the graph",
    heading: "WHAT TO TIDY",
    rules: &[
        "Tidy only what is listed, and read each node before you change it: hypha show <id> opens it, with its refs.",
        "A set of duplicates: merge it into one finding that keeps the evidence of all of them: hypha add finding \
         \"<merged title>\" --refs <the refs of all of them> --link supersedes:<each of them>. If Hypha refuses the \
         title as similar to a finding outside the set, add --distinct.",
        "A moot task: hypha update <task> --status dropped --reason \"<why it is moot>\".",
        "A LOOSE goal or task stands outside every goal the human set. Read it and the goals (hypha find --kind goal), \
         then put it under the goal it serves: hypha update <id> --link part_of:<goal>. One that serves none of them: \
         hypha update <id> --status dropped --reason \"<why>\".",
        "A contradiction: read both sides and their refs, and retract the one that the evidence does not hold: hypha \
         update <id> --status retracted --reason \"<what the evidence shows>\". Leave it when you are unsure.",
        "Change at most {tidied} nodes in one run, and never retract or supersede a node you did not read: the next run \
         lists what is left. Each change goes through these commands, so Hypha keeps it and it can be undone.",
        "A MARKED node rests on something that changed. Read it, the node its mark names and what replaced that node: \
         hypha show <id> opens one. It still holds: hypha update <id> --reviewed. It needs a change: change it with \
         hypha update <id> --title, --body or --link, or link the node that replaces it with hypha update \
         <replacement> --link supersedes:<id>, then clear the mark with hypha update <id> --reviewed. It no longer \
         holds: hypha update <id> --status retracted --reason \"<what you saw instead>\", or, for a task, hypha update \
         <id> --status dropped --reason \"<why>\".",
        "An area BEHIND its summary gained nodes since it: read what it gained with hypha find --area <area> and the old \
         summary with hypha show <summary>, then write the summary of the area as it stands: hypha add summary \
         \"<what the area holds, in one line>\" --area <area> --body \"<the state of it, in at most 1200 characters>\" \
         --refs <the files or nodes it rests on>. Hypha links it as the successor of the old summary of the area.",
        "PROJECT asks for the summary of the whole project, which every run reads first. Read the goals, their tasks \
         and findings, the open questions and what waits for review (hypha find, hypha show), and a file only where a \
         node points to it; start from the one before and what changed since. Write one line per goal: its id, met \
         or open, what holds with the ids of the verified findings it rests on, what is not verified yet and what is \
         open or at risk; then one line for what waits on the human. Every line names the ids of the nodes it rests \
         on, and Hypha refuses a line without them or with an id it does not know. Write no plans and no advice. Add \
         it without --area: hypha add summary \"<the state of the project, in one line>\" --body \"<the lines>\". \
         Hypha links it as the successor of the one before.",
        "Add no task, and do none of the work of a task.",
    ],
    endings: &[
        "tidied: stop once each set is merged, each moot task dropped, each loose goal and task placed or dropped, each \
         contradiction settled or left, each marked node settled and each area behind its summary has a new one",
        "nothing to tidy: stop when none of the items listed holds up when you read it",
    ],
    actions: &["show", "find", "add", "update"],
    adds: false,
};
