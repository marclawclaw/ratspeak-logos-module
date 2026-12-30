#!/usr/bin/env bash
# Runs a command in a network of its own that has loopback and nothing else.
exec unshare -rn python3 -I -c '
import fcntl, os, socket, struct, sys
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
SIOCSIFFLAGS, IFF_UP_RUNNING = 0x8914, 0x41
fcntl.ioctl(s, SIOCSIFFLAGS, struct.pack("16sH14s", b"lo", IFF_UP_RUNNING, b""))
os.execvp(sys.argv[1], sys.argv[1:])' "$@"
