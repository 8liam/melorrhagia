#!/usr/bin/env bash
# Starts the failed jobs of the CI run $1 again when GitHub had no machine for any of them. A job that got a
# machine and failed or ran out of time is never started again: its result stands, and so does that of the run.
#
#   GITHUB_REPOSITORY=owner/name scripts/retry-refused-runners.sh <run id> [--dry-run]
#
# Needs `gh` with a token that may write actions.
set -euo pipefail
run=$1
mode=${2:-}
repository=${GITHUB_REPOSITORY:?}
refusal='not acquired by Runner'
# Fails whenever another job does.
summary='CI passed'

jobs=$(gh api --paginate "repos/$repository/actions/runs/$run/jobs?per_page=100" --jq '
    .jobs[] | select(.conclusion != "success" and .conclusion != "skipped") | "\(.id)\t\(.name)"')
refused=0
while IFS=$'\t' read -r id name; do
    if [[ -z $id || $name == "$summary" ]]; then continue; fi
    messages=$(gh api "repos/$repository/check-runs/$id/annotations" --jq '.[].message')
    if [[ $messages != *"$refusal"* ]]; then
        echo "$name ended for another reason, so the run stays as it is"
        exit 0
    fi
    echo "$name got no machine"
    refused=$((refused + 1))
done <<< "$jobs"
if ((refused == 0)); then echo "no job was refused"; exit 0; fi
if [[ $mode == --dry-run ]]; then echo "would start $refused again"; exit 0; fi
gh run rerun "$run" --repo "$repository" --failed
