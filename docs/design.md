# Design

Why the tool is shaped as it is. Keep it to what the code cannot say: the decisions and the
reasons for them, with links into `src/`.

## What it decides

The pure functions and the rules they apply (the template's: `src/cli.vlt` reads the command
line, `src/app.vlt`'s `outcome` turns it into what to print and the status).

<!-- fill -->

## What it touches

Each capability in `src/ports.vlt`, its live implementation in `src/live.vlt`, and the
in-memory one its scenarios use.

<!-- fill -->

## What it refuses

The inputs it rejects, and how it says so (message and exit status).

<!-- fill -->
