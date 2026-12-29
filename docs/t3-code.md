# Prime Agent in T3 Code

T3 Code runs Prime Agent over the Agent Client Protocol (ACP). It starts `prime-agent --mode acp` once per thread, in the thread's folder.

## Set up

1. Install Prime Agent on the machine that runs the T3 Code server, run `prime-agent` once in a terminal, and sign in with `/login`. T3 Code uses the same credentials.
2. In T3 Code, open **Settings → Providers → Add provider → Set up manually → Run a local command**.
3. Set the command to the absolute path of `prime-agent` (`command -v prime-agent` prints it), and add two arguments, one per row: `--mode` and `acp`.
4. Name it Prime Agent and add it. The models you are signed in to appear in the model picker, with their reasoning levels.

## What works

- Models and reasoning effort switch per thread from the T3 Code picker.
- `/compact`, `/goal`, `/autonomous`, `/refine`, prompt templates, and skills (`/skill:<name>`) are listed under `/`.
- Threads resume after T3 Code restarts, and **List sessions** imports sessions started in the terminal.
- T3 Code's own tools reach Prime Agent as an MCP server.

## Limits

- Prime Agent runs commands with your user permissions and never asks for approval, so T3 Code's permission modes do not restrict it.
- A message sent while Prime Agent is working interrupts the turn and starts a new one.
