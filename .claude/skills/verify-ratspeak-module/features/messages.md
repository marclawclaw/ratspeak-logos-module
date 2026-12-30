# Messages

Somebody writes through the module's node to a person at another Ratspeak node, who writes back. The messages are still there after the node was stopped.

## Driving it with rig

In a run whose module's node has no identity yet:

- **Become somebody.** `rig ask start`, `rig wait state=running`, `rig person Alice`.
- **Out.** `rig say module "Seed swap on Sunday"`, `rig got pia "Seed swap on Sunday"`.
- **In.** `rig say pia "I bring beans"`, `rig got module "I bring beans"`, `rig snap talked`.
- **Keep.** `rig ask stop`, `rig gone`, `rig ask start`, `rig wait state=running`, `rig same`, `rig got module "I bring beans"`.
- **Still connected.** `rig say module "See you there"`, `rig got pia "See you there"`.
- **Proof.** `steps.log` has the addresses of both, and each text at the side that got it.

## Gotchas

- `rig person` works once in a run, as it makes a new identity.
- Two nodes on one computer say nothing about how fast or how surely messages cross a real network.
- Not driven: files, pictures, groups and reactions.
