#!/usr/bin/env bash
# setup.sh DIR: DIR/paperless-ngx on a branch refactor/documents against main. The branch is four real
# paperless-ngx commits put together, cut down to the files they touch. Fetches from GitHub once.
set -euo pipefail
mkdir -p "$1"; dir=$(cd "$1" && pwd); src="$dir/src.git"; repo="$dir/paperless-ngx"
[ -d "$src" ] || { git init -q --bare "$src"; git -C "$src" fetch -q --filter=blob:none --depth 1200 https://github.com/paperless-ngx/paperless-ngx.git dev:dev; git -C "$src" remote add origin https://github.com/paperless-ngx/paperless-ngx.git; git -C "$src" config remote.origin.promisor true; git -C "$src" config remote.origin.partialclonefilter blob:none; }
rm -rf "$repo"; mkdir -p "$repo"; cd "$repo"
git init -q -b main; git config user.name demo; git config user.email demo@example.com
side() { # side SUFFIX: each file as the commit left it, or as it was before with ^
  while read -r sha files; do for f in $files; do
    mkdir -p "$(dirname "$f")"; git -C "$src" show "$sha$1:$f" > "$f.new" 2>/dev/null && mv "$f.new" "$f" || rm -f "$f.new"
  done; done <<'L'
60709b831 src/documents/bulk_edit.py
43406f44f src/documents/signals/handlers.py
350684cd6 src/documents/consumer.py src/paperless/parsers/tesseract.py src/paperless/parsers/utils.py
b783d5e8 src/documents/caching.py src/paperless/cache.py
L
}
side ^; git add -A; git commit -qm base
git switch -qc refactor/documents; side ""; git add -A; git commit -qm "four real paperless-ngx commits"
git diff --stat main
