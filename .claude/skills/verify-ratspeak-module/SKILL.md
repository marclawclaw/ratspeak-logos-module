---
name: verify-ratspeak-module
description: Prove that the packaged ratspeak_node_module runs a working Ratspeak node in a real Logos daemon - another module starts it, messages go to a second node and back, nothing stays behind after an unload or a crash. Use after changing the module, its package, run.sh or the Ratspeak version, or before saying that the node works.
---

# Verify the Ratspeak node module

`ratspeak_node_module` has no screen: other Logos modules call it. The script [`rig`](rig) installs the real package in a real Logos daemon, and calls it through a small module, as Hurdling Cats' Ratspeak adapter would. A second Ratspeak node stands for another person, Pia. A proof is **the log of the steps and the snapshots, read by you**.

Each run has its own network, which leads nowhere, and its own Logos directory. It can't touch a public Reticulum network, nor a Logos or Ratspeak of the person, and runs can go side by side. It needs Linux, Nix with flakes and `unshare`.

## The short way

From the root of the repository:

```sh
rig=.claude/skills/verify-ratspeak-module/rig
$rig build                  # after each change; new files must be known to git (git add)
$rig start && $rig doctor
$rig follow messages        # one feature of features/
$rig stop                   # prints where the evidence is
```

## Launch

- `rig build` builds the package `.#lgx`, the calling module `.#test-caller-lgx`, `logosctl`, and Ratspeak's programs `.#ratspeak`. The first time compiles Ratspeak, about ten minutes on four cores.
- `rig start`: "ready" means that the module answers the calling module, and that Pia's node answers. The module's node doesn't run yet: `rig ask start`. It refuses if the sources changed since the build.
- `rig stop` ends it.

## Doctor

`rig doctor` changes nothing. It checks that the build is of the sources as they are, that the network leads nowhere, that the daemon, the module and Pia's node answer, and that both are of the right version. Run it first when anything looks off.

## Drive

Read [`features/README.md`](features/README.md), then the file of the feature. If a change isn't covered by one, drive it by hand and add it. `rig` without arguments lists all commands. Each fails when it isn't so.

## Evidence

It is in `target/verify-ratspeak-module/evidence/<date>-<time>-<run>/`, which git ignores:

| File | What |
|---|---|
| `steps.log` | The commit, then each command with its time, output and result |
| `<name>.txt` | The snapshots: the status, the run's processes, its open ports |
| `node.log`, `pia.log`, `daemon.log` | What the nodes and Logos wrote |

What counts as a proof:

- **Through Logos.** Ask through the calling module (`rig ask`), not by starting `ratspeakd` or the Rust code yourself.
- **Messages at the other side.** "Running" says little. Look in Pia's node for what was sent through the module's.
- **The system, not only the status.** After a stop, `rig gone` looks for processes and the socket.
- **Stand-ins named.** Pia's node is a real one, of the same build, on the same computer. The package is the one for Nix builds of Logos (`.#lgx`), run by `logosctl`. Say so.

## Cleanup

`rig stop` ends every process in the run's own network, and only those, then deletes the run's directory in `/tmp`. It fails if something had to be killed, because then the module left it behind. Run it after a failed try as well. The evidence is never deleted.

## What this doesn't cover

- **A public Reticulum network,** and other apps for LXMF, such as Sideband.
- A released Basecamp, which takes `.#lgx-portable`.
- The system's keyring: the run has none, so the key of the profile is in a file.
- Hurdling Cats' use of the node. That belongs to `verify-hurdling-cats` in its repository.
