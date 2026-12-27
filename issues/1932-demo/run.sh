#!/usr/bin/env bash
# run.sh MERL AGENT ARGS...: what cast.py records: a prompt that types `merl ARGS`, with the scripted
# agent beside it when AGENT is yes, and the prompt again after q
here=$(cd "$(dirname "$0")" && pwd); MERL=$1; AGENT=$2; shift 2
[ "$AGENT" = yes ] && { "$here/agent.sh" "$MERL" >/dev/null 2>&1 & }
"$MERL" "$@"
merl() { "$MERL" "$@"; }
while printf '$ ' && read -r line; do eval "$line"; done
