# Ratspeak node module verification map

What other modules get from `ratspeak_node_module`. Read this page before driving it, then use the file of the feature as the recipe.

- `rig` stands for `.claude/skills/verify-ratspeak-module/rig`, run from the root of the repository.
- Each recipe wants a run where `rig doctor` finds nothing wrong.
- `rig follow <feature>` runs every command in backticks that starts with `rig`, up to the feature's Gotchas, in order, until one fails. So each such command there must be complete.
- Follow them within one run, in the order below: `messages` makes the identity that `endings` looks for.
- Stop at the first failure, look at `rig snap failed` and the logs, then `rig stop`. Never weaken a recipe to make it pass.
- Each file's Gotchas lists what its recipe leaves out. Say so in a report.

## Features

- [Start and stop](./start-and-stop.md): who may ask, the socket, the version, the event, and nothing left after a stop.
- [Messages](./messages.md): to another node and back, and still there after a restart.
- [Unloading and crashes](./endings.md): no node left behind, and the same person after coming back.
