#!/usr/bin/env bash
set -uo pipefail
network='was not found in any of the following sources|Could not (resolve|GET|HEAD)|Read timed out|Connect timed out|Connection reset|Received status code (429|5[0-9][0-9])'
untrusted='Dependency verification failed|failed verification'
log=$(mktemp)
trap 'rm -f "$log"' EXIT
status=1
for try in 1 2 3; do
  "$@" 2>&1 | tee "$log"
  status=${PIPESTATUS[0]}
  [ "$status" -ne 0 ] || exit 0
  ! grep -qE "$untrusted" "$log" || exit "$status"
  grep -qE "$network" "$log" || exit "$status"
  [ "$try" -lt 3 ] || break
  echo "::warning::Gradle could not download what the build needs (try $try of 3); trying again in $((try * 30)) s"
  sleep $((try * 30))
done
exit "$status"
