#!/usr/bin/env bash
# setup.sh DIR: httpx@b5addb6 in DIR/httpx with an origin beside it, on master, and a branch
# agent/stricter-lint: an agent turned on more ruff rules and ruff changed the code. Needs uvx.
set -euo pipefail
mkdir -p "$1"; dir=$(cd "$1" && pwd)
[ -d "$dir/httpx-origin.git" ] || git clone -q --bare https://github.com/encode/httpx.git "$dir/httpx-origin.git"
git -C "$dir/httpx-origin.git" update-ref refs/heads/master b5addb6
rm -rf "$dir/httpx"; git clone -q -b master "$dir/httpx-origin.git" "$dir/httpx"; cd "$dir/httpx"
git config user.name demo; git config user.email demo@example.com; git remote set-head origin master
git checkout -q -B agent/stricter-lint
python3 - <<'P'
s = open('pyproject.toml').read()
s = s.replace('''select = ["E", "F", "I", "B", "PIE"]
ignore = ["B904", "B028"]
''', '''select = ["E", "F", "I", "B", "PIE", "SIM", "RET", "PLR", "PERF", "RUF"]
ignore = ["B904", "B028", "PLR2004", "PLR0911", "RUF012", "RUF036", "RUF100", "SIM102", "SIM117", "PERF203", "PERF401"]

[tool.ruff.lint.pylint]
max-args = 20
max-positional-args = 17
max-branches = 15
max-statements = 62
''')
s = s.replace('''"__init__.py" = ["F403", "F405"]
''', '''"__init__.py" = ["F403", "F405"]
"tests/*" = ["PLR", "RUF", "SIM", "RET", "PERF"]
''')
open('pyproject.toml', 'w').write(s)
P
uvx -q ruff check --fix --unsafe-fixes httpx >/dev/null || true; uvx -q ruff format -q httpx; rm -rf .ruff_cache
git add -A; git commit -qm "Lint: turn on SIM, RET, PLR, PERF and RUF, and fix what they flag"
git push -qf origin agent/stricter-lint
mkdir -p .git/merl/review/agent
printf '# commit %s\npyproject.toml\nhttpx/_urlparse.py\nhttpx/_client.py\nhttpx/_models.py\nskip httpx/__init__.py\n' "$(git rev-parse HEAD)" > .git/merl/review/agent/stricter-lint
[ "${2:-review}" = read ] && git checkout -q master || true
