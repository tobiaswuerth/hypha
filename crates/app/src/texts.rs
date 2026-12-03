pub const INSTRUCTIONS: &str = "Hypha holds this project's tasks and knowledge, shared by its agents.

Nobody started you with a brief, so you work by hand: call orient first, claim with next before you work, record what \
                                others need with add (findings with refs to the evidence, tasks with a criterion, \
                                questions to the human with to), and finish with conclude and at least one finding, \
                                also when it did not work.

On the command line, set HYPHA_AGENT=<your name> first.";

pub const BRIEFED: &str = "Hypha started you for one job on this project. Your brief says what to do and how to end: \
                           follow it. These tools are all your role may call.";

pub const SETUP: &str = "Next, open the project in the view and let Hypha run its agents:

  hypha serve

In the view, say where the project starts and what its target is, set the command that starts your agent for one job,
and press Start. The same from the command line:

  hypha add goal \"<the target>\" --criterion \"<how to tell that it is reached>\" --body \"<where things stand>\"
  hypha drive --command \"<your agent's command> \\\"Read {file} and do what it says\\\"\" --start

hypha serve gives a fresh agent one job at a time, with the role the project needs next: plan, work, review or rethink.
";
