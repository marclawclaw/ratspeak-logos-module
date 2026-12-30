# Runs "$@", and ends it when standard input closes: when the module lets go of it, and also when the module's process
# is killed, which gives nobody the time to clean up.
exec 3<&0 </dev/null
"$@" 3<&- &
node=$!
(read -r _ <&3; kill "$node"; sleep 10; kill -9 "$node") 2>/dev/null &
watch=$!
exec 3<&-
wait "$node"
code=$?
kill "$watch" 2>/dev/null
exit "$code"
