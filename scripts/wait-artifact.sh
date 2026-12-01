#!/usr/bin/env bash
set -euo pipefail
usage="usage: GH_TOKEN=<token> $0 <artifact name> <job name> <folder>"
name=${1:?$usage}
job=${2:?$usage}
into=${3:?$usage}
actions=repos/$GITHUB_REPOSITORY/actions
run=$actions/runs/$GITHUB_RUN_ID
field() { gh api "$run/jobs?per_page=100" --jq ".jobs[] | select(.name == \"$job\") | .$1 // \"\""; }
fresh() {
  local since
  since=$(field started_at)
  [ -n "$since" ] || return 0
  gh api "$run/artifacts?name=$name&per_page=100" --jq "[.artifacts[] | select((.expired | not) and .created_at >= \"$since\")] | sort_by(.created_at) | last | .id // \"\""
}
fetch() {
  local zip status=0
  zip=$(mktemp)
  { gh api "$actions/artifacts/$1/zip" >"$zip" && mkdir -p "$into" && unzip -oq "$zip" -d "$into"; } || status=1
  rm -f "$zip"
  return "$status"
}
while [ "$SECONDS" -lt 2400 ]; do
  id=$(fresh) || { sleep 15; continue; }
  case $id in
    '') ;;
    *[!0-9]*) sleep 15; continue ;;
    *)
      fetch "$id" && exit 0
      echo "::warning::$name is listed but could not be downloaded yet; trying again"
      sleep 10
      continue
      ;;
  esac
  state=$(field conclusion) || { sleep 15; continue; }
  case $state in
    failure | cancelled | skipped) echo "::error::$job ended as $state, so $name will not exist"; exit 1 ;;
  esac
  sleep 15
done
echo "::error::$name was not uploaded in time"
exit 1
