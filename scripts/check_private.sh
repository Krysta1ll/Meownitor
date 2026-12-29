#!/usr/bin/env bash
# check_private.sh [folder]: fails when a tracked file, or a file in the folder, holds what looks like a billing account or a project id
# of Google Cloud, or one of the ids in this Mac's own ledger. Says where, never what.
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."

LOOKS='(^|[^0-9A-Fa-f])[0-9A-F]{6}[-_][0-9A-F]{6}[-_][0-9A-F]{6}([^0-9A-Fa-f]|$)'      # billing account, also in the name of its export table
LOOKS+='|project-[0-9a-f]{8}-[0-9a-f]{4}-|gen-lang-client-[0-9]{6,}'                      # ids Google makes up
LOOKS+='|(^|[^a-z0-9-])[a-z]{4,}-[a-z]{4,}-[0-9]{6}(-[a-z][0-9])?([^a-z0-9-]|$)'
LOOKS+='|projects/[0-9]{9,}|[a-z0-9-]+@[a-z0-9-]+\.iam\.gserviceaccount\.com'

OWN="$(mktemp)"; trap 'rm -f "$OWN"' EXIT
for ledger in "$HOME/Library/Application Support/"{Meownitor,PulseMac}/gcp_ledger.json; do
    [ -f "$ledger" ] || continue
    { grep -oE '"(billing_account_id|bq_project_id|project_id|gcp_credit_id)"[[:space:]]*:[[:space:]]*"[^"]{6,}"' "$ledger" || true; } | sed -E 's/.*"([^"]+)"$/\1/' >> "$OWN"
done
sort -u -o "$OWN" "$OWN"

if [ $# -gt 0 ]; then list() { find "$1" -type f -print0; }
elif git rev-parse --git-dir >/dev/null 2>&1; then list() { git ls-files -z; }
else exit 0; fi

bad=0
while IFS= read -r -d '' f; do
    [ -f "$f" ] || continue
    # in a text the line, in a program only the file
    hits="$( { LC_ALL=C grep -naE "$LOOKS" "$f" || true; [ ! -s "$OWN" ] || LC_ALL=C grep -naFf "$OWN" "$f" || true; } | cut -d: -f1 | sort -un | head -5 | tr '\n' ' ')"
    [ -z "$hits" ] || { echo "Looks like a billing account or project id: $f, line $hits" >&2; bad=1; }
done < <(list "$@")
[ $bad = 0 ] || exit 1
echo "No billing account or project id in ${1:-the tracked files}."
