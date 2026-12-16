#!/bin/sh
set -eu
log=${RUNNER_TEMP:-/tmp}/flatpak-clock
summary=${GITHUB_STEP_SUMMARY:-/dev/stdout}
case ${1:?usage: $0 mark NAME | report TITLE} in
  mark)
    printf '%s %s\n' "$(date +%s)" "${2:?usage: $0 mark NAME}" >> "$log"
    ;;
  report)
    test -s "$log" || exit 0
    now=$(date +%s)
    {
      printf '### %s\n\n| Step | Minutes |\n| --- | ---: |\n' "${2:-Flatpak}"
      awk -v now="$now" '
        NR > 1 { printf "| %s | %.1f |\n", name, ($1 - at) / 60 }
        { at = $1; name = $2 }
        END {
          if (name != "done") printf "| %s (stopped here) | %.1f |\n", name, (now - at) / 60
          printf "\n"
          if (name != "done") printf "**Stopped during `%s`**: it passed its time limit or failed; the minutes above say where the time went.\n", name
        }' "$log"
      printf '\nCache of the Rust build: %s\n' "${CACHE_HIT:-not used}"
    } >> "$summary"
    ;;
  *)
    echo "usage: $0 mark NAME | report TITLE" >&2
    exit 2
    ;;
esac
