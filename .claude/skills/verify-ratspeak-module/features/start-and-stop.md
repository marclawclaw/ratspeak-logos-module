# Start and stop

A module asks for a Ratspeak node and gets one that answers at a socket. When it no longer needs it, the node ends.

## Driving it with rig

In a fresh run:

- **Before anybody asks.** `rig wait state=stopped socket=none users=none`, `rig snap idle`. The snapshot has one Ratspeak node: Pia's.
- **Something that is no module asks.** `rig refused`. The answer has the code `not_allowed`.
- **Ask for it.** `rig ask start`, `rig wait state=running problem=none users=ratspeak_node_test_caller`. The first time, this includes unpacking the program.
- **The event.** `rig heard`.
- **It is what it says.** `rig version`, `rig local`, `rig snap running`. The snapshot has the node under the module's process.
- **Stop.** `rig ask stop`, `rig wait state=stopped socket=none users=none`, `rig gone`, `rig snap stopped`.
- **Again.** `rig ask start`, `rig wait state=running`, `rig ask stop`, `rig gone`.
- **Proof.** In `idle.txt`, `running.txt` and `stopped.txt`, compare the processes.

## Gotchas

- `running` says nothing about connections: a new node has none.
- Not driven: two modules that need the node at once. `cargo test` in `rust-lib/core` covers that, with a script in Ratspeak's place.
