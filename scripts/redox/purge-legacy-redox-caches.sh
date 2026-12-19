#!/usr/bin/env bash
set -euo pipefail

: "${GH_TOKEN:?GH_TOKEN must be provided}"
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY must be provided}"
command -v gh >/dev/null 2>&1 || { echo "gh CLI is required" >&2; exit 127; }

endpoint="/repos/${GITHUB_REPOSITORY}/actions/caches?per_page=100"
filter='.actions_caches[] | select(.key | (startswith("ws10-redox-build-") or startswith("redox-build-Linux-"))) | .id'
cache_ids="$(gh api --paginate "$endpoint" --jq "$filter")"
deleted=0

while IFS= read -r cache_id; do
    [[ -n "$cache_id" ]] || continue
    gh api --method DELETE "/repos/${GITHUB_REPOSITORY}/actions/caches/${cache_id}" >/dev/null
    deleted=$((deleted + 1))
done <<< "$cache_ids"

remaining="$(gh api --paginate "$endpoint" --jq "$filter")"
if [[ -n "$remaining" ]]; then
    printf 'Legacy Redox caches remain after purge: %s\n' "$remaining" >&2
    exit 1
fi

printf 'purged_legacy_redox_cache_count=%s\n' "$deleted"
