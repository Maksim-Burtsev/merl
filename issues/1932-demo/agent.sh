#!/usr/bin/env bash
# agent.sh MERL: a scripted agent for the recordings. It waits with --listen as a real one does and
# answers after 4 s (Claude needs about 10) with the words Claude Code wrote in a live run.
MERL=$1; merl() { "$MERL" "$@"; }
line() { grep -n "$1" httpx/_client.py | sed -n "$2p" | cut -d: -f1; }
a=$(line '_timeout = Timeout(timeout)' 1); b=$(line '_timeout = Timeout(timeout)' 2); t=$(line 'def _set_timeout' 1)
while out=$(merl --listen); do
  case $out in *"closed merl"*) exit;; esac
  for id in $(printf '%s\n' "$out" | sed -n 's/^== note \([0-9a-f]*\) .*/\1/p'); do
    note=$(printf '%s\n' "$out" | sed -n "/^== note $id/,/^\$/p"); sleep 4
    case $note in
      *"user: why exactly 17"*"user: "*) echo 'Take PLR out of select (pyproject.toml:99) and drop the pylint block under it (pyproject.toml:102-106).' | merl --todo "$id";;
      *"why exactly 17"*) echo "It's the current maximum: the CLI's main() at httpx/_main.py:452 takes 17 positional arguments, so 16 would fail." | merl --answer "$id";;
      *"can self.timeout"*"user: "*) echo "Drop the dead isinstance check in _set_timeout (httpx/_client.py:$((t + 2))-$((t + 7))) and use self.timeout.as_dict() directly." | merl --todo "$id";;
      *"can self.timeout"*) echo "No. Both the constructor (httpx/_client.py:$a) and the setter (httpx/_client.py:$b) wrap it in Timeout, so the check is always false." | merl --answer "$id";;
      *"who reads this key"*) echo "Nothing in httpx reads it: its transports pass extensions on to httpcore (httpx/_transports/default.py:247, async at :391)." | merl --answer "$id";;
      *) echo 'I have no script for this one.' | merl --answer "$id";;
    esac
  done
done
