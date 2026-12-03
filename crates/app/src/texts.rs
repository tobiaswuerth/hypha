pub const INSTRUCTIONS: &str = "Hypha holds this project's tasks and knowledge, shared by its agents.

If Hypha started you with a brief, the brief says what to do and how to end: follow it, and claim nothing else.

Otherwise: call orient first, claim with next before you work, record what others need with add (findings with refs \
                                to the evidence, tasks and hypotheses with a criterion, questions to the human with \
                                to), and finish with conclude and at least one finding, also when it did not work.

On the command line, set HYPHA_AGENT=<your name> first.";

pub const SETUP: &str = "Next, give the project a goal, and let an agent work on it:

  hypha add goal \"<what success means>\" --criterion \"<how to tell>\"
  hypha work <name> -- <the command that starts your agent's harness> \"Read {file} and do what it says\"

hypha work gives a fresh agent one job as a brief, the planning first while the goal has no task, and settles the job
when the command ends. Run it again for the next job. hypha status shows what the agents do and what needs you.
";
