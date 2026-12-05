use crate::profiles::Profile;

pub const REVIEW: Profile = Profile {
    name: "review",
    summary: "Checks the findings of other runs against their evidence, and the nodes marked for review",
    when: "a finding of a settled task is not verified yet, or, in a driven project, a node is marked for review, and \
     fewer review runs than the policy allows (reviews) left it open or marked",
    doing: "reviews",
    heading: "WHAT TO REVIEW",
    rules: &[
        "Check each finding yourself: open its refs, read the files, run the test or command that shows it. Its \
         author's word is no evidence.",
        "It holds: hypha update <finding> --status verified.",
        "It does not hold: hypha update <finding> --status retracted --reason \"<what you saw instead>\".",
        "A node MARKED for review rests on something that changed. Read it, the node its mark names and what \
         replaced that node: hypha show <id> opens one.",
        "The marked node still holds: hypha update <id> --reviewed.",
        "It needs a change: change it with hypha update <id> --title, --body or --link, or link the node that \
         replaces it with hypha update <replacement> --link supersedes:<id>, then clear the mark with hypha update \
         <id> --reviewed.",
        "It no longer holds: hypha update <id> --status retracted --reason \"<what you saw instead>\", or, for a \
         task, hypha update <id> --status dropped --reason \"<why>\".",
        "Change no file of the project, and do none of the work yourself: a planner reads what you retract.",
    ],
    endings: &[
        "reviewed: stop once every finding above is verified or retracted",
        "marked node: stop once its mark is cleared, or it is retracted, dropped or superseded",
    ],
    actions: &["show", "find", "update"],
    adds: false,
};

pub const TIDY: Profile = Profile {
    name: "tidy",
    summary: "Merges duplicate findings, drops moot tasks and settles contradictions when the graph gets messy",
    when: "the graph holds as many items to tidy as the policy asks (tidy_at), nothing else is due and the graph changed \
     since the last tidy run",
    doing: "tidies the graph",
    heading: "WHAT TO TIDY",
    rules: &[
        "Tidy only what is listed, and read each node before you change it: hypha show <id> opens it, with its refs.",
        "A set of duplicates: merge it into one finding that keeps the evidence of all of them: hypha add finding \
         \"<merged title>\" --refs <the refs of all of them> --link supersedes:<each of them>. If Hypha refuses the \
         title as similar to a finding outside the set, add --distinct.",
        "A moot task: hypha update <task> --status dropped --reason \"<why it is moot>\".",
        "A contradiction: read both sides and their refs, and retract the one that the evidence does not hold: hypha \
         update <id> --status retracted --reason \"<what the evidence shows>\". Leave it when you are unsure.",
        "Change at most {tidied} nodes in one run, and never retract or supersede a node you did not read: the next run \
         lists what is left. Each change goes through these commands, so Hypha keeps it and it can be undone.",
        "Add no task, and do none of the work of a task.",
    ],
    endings: &[
        "tidied: stop once each set is merged, each moot task dropped and each contradiction settled or left",
        "nothing to tidy: stop when none of the items listed holds up when you read it",
    ],
    actions: &["show", "find", "add", "update"],
    adds: false,
};

pub const DECIDE: Profile = Profile {
    name: "decide",
    summary: "Answers a question to the human itself, and turns an answer of the human into work",
    when: "a question to the human or to all is open and fewer decide runs than the policy allows (decisions) left it \
     open, or the human answered one and no decide run has taken it up since",
    doing: "decides",
    heading: "WHAT TO DECIDE",
    rules: &[
        "Read before you decide: hypha show <id> opens a node named above, hypha find \"<words>\" searches what the \
         project knows.",
        "An OPEN question: lay out at least three options, each with what it costs and risks, and choose the one that \
         best serves the goals of the project.",
        "Record the choice: hypha add decision \"<the choice>\" --body \"<the options, and why this one>\" --link \
         answers:<question>. Linking it settles the question, and the tasks that waited on it are free.",
        "Then turn the decision into work: add the tasks that follow from it, each with a criterion and --from \
         <the decision>, or, for what must hold before a waiting task can go on, a goal that blocks it: hypha add goal \
         \"<what must hold>\" --criterion \"<how to tell>\" --blocks <the task>.",
        "Leave the question open only when the answer needs what only the human has: an account, money, a secret or a \
         preference only they can state. Say so: hypha update <question> --version <the version hypha show gives> \
         --body \"<what only the human can give, and the options you see>\".",
        "A question the human ANSWERED: that answer is the decision, so do not decide again: turn it into work as \
         above, with --from naming the answer.",
        "A question the human LEFT TO YOU: choose, and do not leave it open.",
        "Claim no task, and do none of the work yourself: Hypha hands the tasks to workers.",
    ],
    endings: &[
        "decided: stop once the decision is recorded and the work that follows from it is added",
        "left to the human: hypha update <question> --version <the version> --body \"<what only the human can give, and \
         the options you see>\"",
    ],
    actions: &["show", "find", "add", "update"],
    adds: true,
};
