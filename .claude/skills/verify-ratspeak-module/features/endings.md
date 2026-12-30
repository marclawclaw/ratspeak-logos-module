# Unloading and crashes

However the module, its process or Logos ends, no node stays behind. The next start has the same person with the same messages.

## Driving it with rig

After `messages`, in the same run:

- **Unload.** `rig ask start`, `rig wait state=running`, `rig snap before`, `rig logos unload`, `rig gone`, `rig snap unloaded`, `rig logos load`, `rig wait state=stopped`, `rig ask start`, `rig wait state=running`, `rig same`.
- **The node crashes.** `rig kill node`, `rig renewed`, `rig same`, `rig snap after-node-crash`. Nobody asked again.
- **The module crashes.** `rig kill module`, `rig gone`, `rig snap after-module-crash`.
- **Logos crashes.** `rig logos unload`, `rig logos load`, `rig ask start`, `rig wait state=running`, `rig kill daemon`, `rig gone`, `rig snap after-daemon-crash`.
- **Back again.** `rig logos start`, `rig logos load`, `rig ask start`, `rig wait state=running`, `rig same`, `rig got module "I bring beans"`, `rig say pia "Still there?"`, `rig got module "Still there?"`.
- **Proof.** No snapshot named `unloaded` or `after-…-crash` has a process of the module's node, except `after-node-crash`, where it is a new one.

## Gotchas

- Who asked for the node is forgotten when the module ends. The modules that need it have to call `start()` again.
- After several crashes, the wait before the next try grows, up to a minute.
- A `sleep 10` in a snapshot is what is left of run.sh, and ends by itself.
- Not driven: a computer that loses power, and a full disk.
