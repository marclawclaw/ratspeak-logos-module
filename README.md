# Ratspeak node for Logos

`ratspeak_node_module` is a Logos core module that runs a [Ratspeak](https://ratspeak.org) node for the modules that need one,
so that nobody has to install Ratspeak. Ratspeak is a messenger on [Reticulum](https://reticulum.network), and works with other
apps for LXMF messages, such as Sideband. The module comes with `ratspeakd`, the node of Ratspeak Core 1.0.3.

**It has not been on a public Reticulum network yet.** Its tests use real nodes that find each other on one computer.

> [!IMPORTANT]
> **The packages are for non-commercial use only,** because of two parts of Ratspeak: see [Licence](#licence).

## Using it from a module

Name `ratspeak_node_module` in your module's `dependencies`, then:

1. Call `start()`. It answers at once.
2. Call `status()` until its `state` is `running`, and again whenever `status_changed` comes. `socket` is the path of the Unix
   socket where the node takes calls, in [Ratspeak's host protocol](https://github.com/ratspeak/ratspeak-core/blob/v1.0.3/docs/host-protocol.md).
3. Call `stop()` when you no longer need the node. It ends when no module needs it.

[module.lidl](module.lidl) has the whole contract. A new node has no identity and no connections: make them with
`api_setup_create` and `api_setup_restart`, then for example `add_tcp_connection`.

## What to know

- **The node is a program of its own,** which the module starts, looks after and ends. It ends with the module, also when the
  module's process is killed. When it ends by itself, it is started again, after up to a minute.
- **All modules share one profile:** the identity, messages, contacts and connections in the node are the same for each module
  that uses it, and each may change them.
- **It is not the person's own Ratspeak.** It has its own profile, in the module's directory. Losing that directory loses the
  identity and its address, and the module makes no backup.
- **Messages and keys are encrypted on disk.** The key is in the system's keyring. Without one it is in a file beside them, which
  protects little.
- **Any program of the same user can use it,** as with every Ratspeak node: the socket asks for no password.
- **It connects to nobody by itself.** The servers that a module adds see this computer's IP address.
- **Left out:** voice calls, whose licence doesn't allow them here, and radios on USB or Bluetooth, hardware keys and web access,
  which need libraries that a program for any Linux can't bring along.
- **It doesn't update itself.** A new release of Ratspeak Core needs one of this module: [ratspeak.nix](ratspeak.nix) says how.
- Linux on x86-64 only.

## Building and testing

- `nix build .#lgx` for a Basecamp built with Nix, `nix build .#lgx-portable` for a released one. The first time, this compiles
  Ratspeak Core, which takes ten minutes or more.
- `nix build .#ratspeak`: only `ratspeakd` and `ratspeakctl`.
- `cargo test` in `rust-lib/core`: with scripts in Ratspeak's place.
- `RATSPEAK=$(nix build --no-link --print-out-paths .#ratspeak)/bin tests/live.sh`: real nodes.
- `.claude/skills/verify-ratspeak-module/rig`: the package in a Logos daemon, with messages going to another node and back, and
  crashes. [SKILL.md](.claude/skills/verify-ratspeak-module/SKILL.md) says how, for people and agents.

The last two give themselves a network without a way out, so they never reach anybody. They need Linux.

## Licence

The code here is under MIT or Apache-2.0. The packages also contain `ratspeakd`, built from
[Ratspeak's own source](https://github.com/ratspeak/ratspeak-core/releases/download/v1.0.3/RatspeakCore-v1.0.3-source.tar.gz).
Most of that is under the Reticulum License, which forbids use in systems made to harm people and for training AI. Its crates
`ratspeak-bridge` and `ratspeak-bridge-runtime` are under the PolyForm Noncommercial License 1.0.0, and the node can't be built
without them. So the packages are for non-commercial use. [LICENSE-RATSPEAK.md](LICENSE-RATSPEAK.md) goes with them, together
with the texts of these licences.

rsLXST, Ratspeak's voice library, may not be used outside Ratspeak. The build leaves it out, and fails if it would be in.

This is not made, supported or endorsed by the Ratspeak project.
