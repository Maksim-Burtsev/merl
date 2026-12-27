#!/usr/bin/env bash
# notes.sh PROJECT places|asked|taken: puts a thread into the review's notes file before a recording
cd "$1"; f=.git/merl/notes/agent/stricter-lint; mkdir -p "$(dirname "$f")"; line() { grep -n "$1" httpx/_client.py | sed -n "$2p" | cut -d: -f1; }
printf '# merl notes · agent/stricter-lint ← origin/master · %s\n# The user'"'"'s review notes, for you. Answer under a note with `agent:`, or delete its block when it is done.\n\n' "$(git rev-parse --short HEAD)" > "$f"
if [ "$2" = places ]; then
  n=$(line 'isinstance(self.timeout, UseClientDefault)' 1)
  printf 'httpx/_client.py:%s\n>                 if isinstance(self.timeout, UseClientDefault)\ncan self.timeout ever be UseClientDefault here?\nagent: No. Both the constructor (httpx/_client.py:%s) and the setter (httpx/_client.py:%s) wrap it in Timeout, so the check is always false.\n' "$n" "$(line '_timeout = Timeout(timeout)' 1)" "$(line '_timeout = Timeout(timeout)' 2)" >> "$f"; exit
fi
printf 'pyproject.toml:104\n> max-positional-args = 17\nwhy exactly 17?\nagent: It'"'"'s the current maximum: the CLI'"'"'s main() at httpx/_main.py:452 takes 17 positional arguments, so 16 would fail.\n' >> "$f"
[ "$2" = taken ] && printf 'user: then drop PLR and this block\nagent: todo: Take PLR out of select (pyproject.toml:99) and drop the pylint block under it (pyproject.toml:102-106).\n' >> "$f" || true
