#!/usr/bin/env bash
# Kupu OS — ukur RAM sesi (PSS) sesuai PRD §6.4.
set -Eeuo pipefail
IFS=$'\n\t'

uid_target="${1:-$(id -u)}"
tmp_csv="$(mktemp)"
readonly uid_target tmp_csv
trap 'rm -f "$tmp_csv"' EXIT

printf 'pss_kb,pid,comm\n' >"$tmp_csv"

while read -r pid comm; do
  [[ -r /proc/$pid/smaps_rollup ]] || continue
  pss=$(awk '/^Pss:/ {sum += $2} END {printf "%d", sum + 0}' "/proc/$pid/smaps_rollup" 2>/dev/null || printf '0')
  printf '%s,%s,%s\n' "$pss" "$pid" "$comm" >>"$tmp_csv"
done < <(ps -u "$uid_target" -o pid=,comm=)

echo "Top 20 proses berdasarkan PSS (uid=$uid_target):"
echo "-----------------------------------------------"
tail -n +2 "$tmp_csv" | sort -t, -k1,1rn | head -20 |
  awk -F, '{printf "%8.2f MB  pid %-7s %s\n", $1/1024, $2, $3}'

total_kb=$(awk -F, 'NR > 1 {sum += $1} END {printf "%d", sum}' "$tmp_csv")
echo "-----------------------------------------------"
printf 'TOTAL PSS: %.2f MB\n' "$(awk -v t="$total_kb" 'BEGIN {print t/1024}')"
printf 'Budget PRD: 300 MB (idle desktop)\n'
