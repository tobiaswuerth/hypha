pub const INSTRUCTIONS: &str = "Hypha holds this project's tasks and knowledge, shared with other agents. Call orient \
                                first in every session and whenever your context was summarized or cleared. Claim \
                                work with next (claim) before you start it. While you work, record what others need \
                                with add: findings with refs to the evidence, hypotheses with a test criterion, new \
                                tasks. Call checkpoint at milestones. Finish with conclude and at least one finding, \
                                also when it did not work. Ask the human with add question --to human, another agent \
                                with --to <name>. Read the lines after SINCE YOUR LAST CALL in every answer. On the \
                                command line, set HYPHA_AGENT=<your name> first.";

pub const SETUP: &str = "Next, register Hypha as an MCP server over stdio in each agent's harness:

  command  hypha
  args     mcp
  env      HYPHA_AGENT=<the agent's name>

The server looks for the project in the folder it starts in and the folders above it: have the harness start it in
this folder, and set the working folder (often cwd) where the configuration takes one.

Give each agent a name of its own, in the server's env. Not every harness passes its own environment on to the
servers it starts: when the name is set only in the terminal, check that orient names the agent under YOU. Without
a name, the server acts under a nickname such as amber-fox-7k2q.

Add this paragraph to the instructions every agent reads, such as the project's AGENTS.md:
";
