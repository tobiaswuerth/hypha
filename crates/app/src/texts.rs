pub const INSTRUCTIONS: &str =
    "Hypha holds this project's tasks and knowledge, shared with other agents. Do each step \
                                when it happens, never later: the others see only what you record.

1. Call orient first in every session, and again whenever your context was summarized or cleared.
2. Claim before you work: next with claim takes the best ready task, or the planning lease when a goal needs steps. \
                                Work on nothing you have not claimed.
3. Plan in a few broad steps, each with a criterion. A task too big for one session: add its parts (add task with \
                                parent and criterion), release it with conclude, and claim a part.
4. Record as you go, each entry short: findings with refs to the evidence, hypotheses and tasks with a criterion, \
                                questions to the human or another agent with to.
5. Checkpoint at every milestone, so that anyone can go on from there.
6. Finish with conclude and at least one finding, also when it did not work.
7. Read the lines after SINCE YOUR LAST CALL in every answer.

On the command line, set HYPHA_AGENT=<your name> first.";

pub const SETUP: &str = "Start each agent in this folder with a name of its own in HYPHA_AGENT, like HYPHA_AGENT=a \
                         claude. Another harness registers Hypha as an MCP server over stdio:

  command  hypha
  args     mcp
  env      HYPHA_AGENT=<the agent's name>

The server looks for the project in the folder it starts in and the folders above it: have the harness start it in
this folder, and set the working folder (often cwd) where the configuration takes one. Not every harness passes its
own environment on to the servers it starts: check that orient names the agent under YOU. Without a name, the server
acts under a nickname such as amber-fox-7k2q.
";
