#!/usr/bin/env bash
# Submits a frozen release or probe to CodinGame through its public API, follows
# its ranking and records its rank (ADR 0047, ADR 0060; skill deliver-release).
#
#   submit GAME FILE.rs [--submit [--replace-unrecorded]]
#   follow GAME [--submission ID] [--max-hours H] [--pasted]
#          [--write [--entry ENNN] [--append]]
#   record GAME [--submission ID] [--pasted] [--write [--entry ENNN] [--append]]
#
# GAME is a folder of games/ whose evaluation.env sets CODINGAME_PUZZLE.
#
# A submission needs the owner's approval of that release or probe in the
# conversation (ADR 0047, ADR 0060), so submit sends nothing without --submit:
# it prints what it would send and which submission it would replace. FILE is a
# .rs file directly in games/GAME/releases/ or games/GAME/probes/, frozen:
# identical to its blob at HEAD, and pushed, as origin/main has it, or, when
# main lacks it, the current branch's remote ref (no fetch is made). A file that
# differs from main's is always refused. It is sent unchanged. --submit refuses
# to replace a submission that codingame-submissions.txt lacks (ours sent
# without being recorded, or pasted) unless --replace-unrecorded is given. The
# POST is sent once: only an answer 429 (not received) is tried again, at most 5
# times. After any other failure, look at GET /puzzles/<puzzle>/submissions
# before sending anything again. A submission is added to
# games/GAME/codingame-submissions.txt, which is left to be committed.
#
# follow polls /progress every 120 s until the ranking has ended, printing a
# line when the percentage or the rank changes, then does what record does,
# with the same --write, --entry, --append and --pasted. follow --write is the
# normal way to record a rank. It stops after --max-hours (6; status 0; run it
# again to resume), and with status 1 when another submission replaced the one
# followed, whose final rank can then no longer be read; an older one still
# shown (just after submit) is waited for, 5 polls. A network error or a 5xx is
# tried again at the next poll, at most 5 times in a row. Without --submission,
# follow and record take the last line of codingame-submissions.txt.
#
# record prints the value of the journal entry's cg_rank. Games that other
# players' submissions cause keep coming after our ranking ended, so only a
# follow that saw the ranking in progress and then ended writes "ranking ended
# <today, UTC>" and counts "its ranking games"; otherwise the value says when it
# was read, and counts the games played by then. It refuses when CodinGame's
# code of the submission is not the local file, final newlines apart: a file
# pasted on the website loses its last one. --pasted says that the owner pasted
# it, rather than a session submitting it through the API. --write puts the
# value in the front matter of the entry and changes no other line: a probe's
# entry is in its name; a release's is the only one with "release: <name>" and
# no shipped_with, or among several the only one that holds a rank; otherwise
# name it with --entry. A rank already there is kept: --append puts the new one
# before it, so that the latest comes first (ADR 0072). It then regenerates the
# tables of results (scripts/results-tables.sh --write). The roadmap stays by
# hand, and a change of records only goes in the next experiment's pull request.
#
# The token is read from ${CODINGAME_TOKEN_FILE:-$HOME/.config/codingame/token}
# and reaches curl through a header file, never an argument. Environment:
# CODINGAME_API (base URL), CODINGAME_CURL (curl program), CODINGAME_PACE
# (seconds between requests, 0.6), CODINGAME_SLEEP (program that waits, sleep),
# CODINGAME_FOLLOW_SECONDS (between polls, 120), CODINGAME_NOW (the time as
# epoch seconds, or a file holding them; for tests). Needs bash, curl, git and
# jq. Exit status: 0 done, 1 error, 2 wrong usage, 3 CodinGame refused the token
# (401). Runs on Linux, not on Windows.
set -euo pipefail
export LC_ALL=C.UTF-8

usage() {
  cat <<'USAGE'
Usage: scripts/submit-release.sh submit GAME FILE.rs
                [--submit [--replace-unrecorded]]
       scripts/submit-release.sh follow GAME [--submission ID] [--max-hours H]
                [--pasted] [--write [--entry ENNN] [--append]]
       scripts/submit-release.sh record GAME [--submission ID] [--pasted]
                [--write [--entry ENNN] [--append]]

  GAME             a folder of games/ whose evaluation.env sets CODINGAME_PUZZLE
  FILE.rs          a committed and pushed file of games/GAME/releases/ or
                   games/GAME/probes/
  --submit         really send it; without it, submit is a dry run. A submission
                   needs the owner's approval of that release or probe in the
                   conversation (ADR 0047, ADR 0060)
  --replace-unrecorded
                   submit: replace a submission that
                   codingame-submissions.txt lacks
  --submission ID  default: the last line of games/GAME/codingame-submissions.txt
  --max-hours H    follow: stop (status 0, resumable) after H hours (6)
  --pasted         follow, record: the owner pasted the file on CodinGame
  --write          follow, record: put the value in the entry's cg_rank
  --entry ENNN     with --write: that entry
  --append         with --write: put the value before the rank already there

The header comment of the script says the rest.
USAGE
}
die() { # die <status> <message>
  echo "submit-release.sh: $2" >&2
  exit "$1"
}
bad_usage() {
  usage >&2
  exit 2
}

orig_pwd="$PWD"
cd "$(dirname "$0")/.."

for arg in "$@"; do
  if [[ $arg == -h || $arg == --help ]]; then
    usage
    exit 0
  fi
done
cmd="${1:-}"
case "$cmd" in
  submit | follow | record) ;;
  *) bad_usage ;;
esac
shift
only() { # only <commands>: the option just read belongs to one of them
  case " $1 " in *" $cmd "*) ;; *) bad_usage ;; esac
}
positional=()
send=false submission="" max_hours=6 write=false append=false entry="" pasted=false replace_unrecorded=false
while (($#)); do
  case "$1" in
    --submit)
      only submit
      send=true
      shift
      ;;
    --replace-unrecorded)
      only submit
      replace_unrecorded=true
      shift
      ;;
    --submission)
      only "follow record"
      [[ ${2:-} =~ ^[0-9]+$ ]] || bad_usage
      submission="$2"
      shift 2
      ;;
    --max-hours)
      only follow
      [[ ${2:-} =~ ^([0-9]+\.?[0-9]*|\.[0-9]+)$ ]] || bad_usage
      max_hours="$2"
      shift 2
      ;;
    --pasted)
      only "follow record"
      pasted=true
      shift
      ;;
    --write)
      only "follow record"
      write=true
      shift
      ;;
    --append)
      only "follow record"
      append=true
      shift
      ;;
    --entry)
      only "follow record"
      [[ ${2:-} =~ ^E[0-9]+$ ]] || bad_usage
      entry="$2"
      shift 2
      ;;
    -*) bad_usage ;;
    *)
      positional+=("$1")
      shift
      ;;
  esac
done
game="${positional[0]:-}"
[[ $game =~ ^[a-z0-9][a-z0-9-]*$ ]] || bad_usage
if [[ $cmd == submit ]]; then
  ((${#positional[@]} == 2)) || bad_usage
else
  ((${#positional[@]} == 1)) || bad_usage
fi
if [[ $write == false ]] && { [[ $append == true ]] || [[ -n $entry ]]; }; then
  bad_usage
fi

for tool in jq git; do
  command -v "$tool" >/dev/null || die 1 "$tool is required"
done
curl_bin="${CODINGAME_CURL:-curl}"
command -v "$curl_bin" >/dev/null || die 1 "$curl_bin is required"

env_file="games/$game/evaluation.env"
[[ -f $env_file ]] || die 1 "no $env_file"
puzzle="$(sed -n 's/^CODINGAME_PUZZLE=//p' "$env_file" | tail -n 1)"
[[ -n $puzzle ]] || die 1 "CODINGAME_PUZZLE is not set in $env_file"
submissions_file="games/$game/codingame-submissions.txt"

token_file="${CODINGAME_TOKEN_FILE:-$HOME/.config/codingame/token}"
[[ -s $token_file ]] || die 1 "no token at $token_file; the device flow that makes one is in docs/CODINGAME.md, section API"

api="${CODINGAME_API:-https://www.codingame.com/api/v1}"
pace="${CODINGAME_PACE:-0.6}"
interval="${CODINGAME_FOLLOW_SECONDS:-120}"

scratch="$(mktemp -d)"
posting=false
cleanup() {
  if [[ $posting == true ]]; then
    echo "submit-release.sh: stopped while the submission was being sent: it may have been received. Look at GET $api/puzzles/$puzzle/submissions before sending anything again." >&2
  fi
  rm -rf "$scratch"
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
(
  umask 077
  token="$(tr -d '[:space:]' <"$token_file")"
  printf 'Authorization: Bearer %s\n' "$token" >"$scratch/auth"
)

nap() { "${CODINGAME_SLEEP:-sleep}" "$1"; }
now_epoch() {
  if [[ -f ${CODINGAME_NOW:-} ]]; then cat "$CODINGAME_NOW"; else echo "${CODINGAME_NOW:-$(date +%s)}"; fi
}

# The status of the last request is left in $status, its body in the file $2.
# Only an answer 429 is tried again, at most 5 times; after that it is left in
# $status for the caller.
status=""
request() { # request <path with query> <body file> [JSON file to POST]
  local url="$api$1" attempt wait post=()
  if [[ -n ${3:-} ]]; then
    post=(-X POST -H "Content-Type: application/json" --data-binary "@$3")
  fi
  for attempt in 1 2 3 4 5 6; do
    sleep "$pace"
    : >"$scratch/headers"
    : >"$2"
    status="$("$curl_bin" -sS --connect-timeout 10 --max-time 60 -D "$scratch/headers" -o "$2" -w '%{http_code}' \
      -H "@$scratch/auth" ${post[@]+"${post[@]}"} "$url" 2>"$scratch/curl-err")" || status=000
    if [[ $status == 401 ]]; then
      posting=false
      die 3 "CodinGame refused the token (401 from $url): it expired or was revoked; the owner makes a new one (docs/CODINGAME.md)"
    fi
    if [[ $status != 429 ]] || ((attempt == 6)); then
      return 0
    fi
    wait="$(tr -d '\r' <"$scratch/headers" | sed -n 's/^[Rr]etry-[Aa]fter: *//p' | tail -n 1)"
    [[ $wait =~ ^[0-9]+$ ]] || wait=5
    echo "rate limited on $url, waiting ${wait}s" >&2
    nap "$wait"
  done
}

# Text from CodinGame on one line, without control or format characters.
# shellcheck disable=SC2016
clean_jq='def clean: tostring | gsub("[\\p{Cc}\\p{Cf}\\x{2028}\\x{2029}]"; "?");'

detail() { # detail <body file>: curl's message and the API's hint
  local text="" hint=""
  if [[ -s $scratch/curl-err ]]; then
    text="curl: $(head -n 1 "$scratch/curl-err" | tr -d '[:cntrl:]')"
  fi
  if [[ -s $1 ]]; then
    hint="$(jq -r "$clean_jq"' .hint // .message // .error // empty | clean' "$1" 2>/dev/null | head -n 1 || true)"
    [[ -z $hint ]] || text+="${text:+; }$hint"
  fi
  [[ -z $text ]] || printf ' (%s)' "$text"
}

# The last answer must be 200 with JSON that satisfies a jq test.
check_answer() { # check_answer <path> <body file> <jq test>
  [[ $status == 200 ]] || die 1 "$api$1 answered $status$(detail "$2")"
  jq -e "$3" "$2" >/dev/null 2>&1 || die 1 "$api$1 answered something unexpected (not JSON, or without the expected members)"
}
must_get() { # must_get <path> <body file> <jq test>
  request "$1" "$2"
  check_answer "$1" "$2" "$3"
}

# --- /progress --------------------------------------------------------------

p_sub="" p_running="" p_pct="" p_score="" p_rank="" p_total="" p_league="" p_lrank="" p_ltotal=""
read_progress() { # read_progress: from $scratch/progress.json ("-": absent)
  local line
  line="$(jq -r "$clean_jq"' def f: if . == null then "-" else clean end;
    [.submission_id, .in_progress, .percentage, .score, .rank, .total, .league, .league_rank, .league_total]
    | map(f) | join("\t")' "$scratch/progress.json")"
  IFS=$'\t' read -r p_sub p_running p_pct p_score p_rank p_total p_league p_lrank p_ltotal <<<"$line"
}
ranking_ended() { [[ $p_pct == 100 && $p_running == false ]]; }

ordinal() { # ordinal <n>
  local suffix=th
  if (($1 % 100 < 11 || $1 % 100 > 13)); then
    case $(($1 % 10)) in
      1) suffix=st ;;
      2) suffix=nd ;;
      3) suffix=rd ;;
    esac
  fi
  echo "$1$suffix"
}
score_text() { # score_text <number>
  [[ $1 =~ ^-?[0-9]+(\.[0-9]+)?([eE]-?[0-9]+)?$ ]] || die 1 "not a score: $1"
  printf '%.2f' "$1"
}
# "Legend, 2nd of 105 (2nd of 957 overall)", or "2nd of 957" without leagues.
rank_text() {
  [[ $p_rank =~ ^[0-9]+$ && $p_total =~ ^[0-9]+$ ]] || die 1 "/progress has no rank"
  if [[ $p_league == - ]]; then
    echo "$(ordinal "$p_rank") of $p_total"
  else
    [[ $p_lrank =~ ^[0-9]+$ && $p_ltotal =~ ^[0-9]+$ ]] || die 1 "/progress has a league but no rank in it"
    echo "$p_league, $(ordinal "$p_lrank") of $p_ltotal ($(ordinal "$p_rank") of $p_total overall)"
  fi
}

# --- submit -----------------------------------------------------------------

run_submit() {
  local path="${positional[1]}" dir file name sha units id line today
  [[ $path == /* ]] || path="$orig_pwd/$path"
  [[ -f $path ]] || die 1 "no such file: ${positional[1]}"
  path="$(realpath "$path")"
  file="$(basename "$path")"
  dir="$(dirname "$path")"
  if [[ -d games/$game/releases && $dir == "$(realpath "games/$game/releases")" ]]; then
    dir="games/$game/releases"
  elif [[ -d games/$game/probes && $dir == "$(realpath "games/$game/probes")" ]]; then
    dir="games/$game/probes"
  else
    die 1 "${positional[1]} is not a file of games/$game/releases/ or games/$game/probes/"
  fi
  [[ $file =~ ^[A-Za-z0-9][A-Za-z0-9._+-]*\.rs$ ]] || die 1 "$file is not a .rs file with a plain name"
  name="${file%.rs}"
  # A copy: what is checked is what is sent.
  cp "$path" "$scratch/code.rs"
  git cat-file blob "HEAD:$dir/$file" >"$scratch/head.rs" 2>/dev/null ||
    die 1 "$dir/$file is not committed: only a frozen file is submitted"
  cmp -s "$scratch/head.rs" "$scratch/code.rs" ||
    die 1 "$dir/$file differs from its committed content: only a frozen file is submitted"
  check_pushed "$dir/$file"
  sha="$(sha256sum "$scratch/code.rs" | cut -d' ' -f1)"
  units="$(jq -n --rawfile code "$scratch/code.rs" '$code | explode | map(if . > 65535 then 2 else 1 end) | add // 0')"

  must_get "/puzzles/$puzzle/progress" "$scratch/progress.json" 'type == "object"'
  read_progress
  echo "game: $game"
  echo "puzzle: $puzzle"
  echo "file: $dir/$file"
  echo "SHA-256: $sha"
  echo "size: $units UTF-16 units"
  if [[ $p_sub == - ]]; then
    echo "replaces: no earlier submission"
  else
    echo "replaces: submission $p_sub, league rank $p_lrank, score $p_score, percentage $p_pct"
    if ! ranking_ended; then
      echo "warning: the ranking of submission $p_sub is still in progress: its final rank will be lost"
    fi
  fi
  local unrecorded=false
  if [[ $p_sub != - ]] && ! recorded "$p_sub"; then
    unrecorded=true
    echo "warning: submission $p_sub is not in $submissions_file: it is unrecorded and may be one of ours (sent without being recorded, or pasted)"
  fi

  jq -n --rawfile code "$scratch/code.rs" '{language: "Rust", code: $code}' >"$scratch/post.json"
  jq -j '.code' "$scratch/post.json" | cmp -s - "$scratch/code.rs" ||
    die 1 "$dir/$file would not be sent byte for byte (not valid UTF-8?): nothing is sent"
  if [[ $send == false ]]; then
    echo "dry run: nothing was sent. --submit sends it, only on the owner's approval of this release in the conversation (ADR 0047, ADR 0060)."
    return 0
  fi

  [[ $unrecorded == false || $replace_unrecorded == true ]] ||
    die 1 "submission $p_sub is unrecorded: record it in $submissions_file, or give --replace-unrecorded; nothing was sent"
  # request tries a 429 again (not received), and nothing else.
  posting=true
  request "/puzzles/$puzzle/submissions" "$scratch/answer.json" "$scratch/post.json"
  posting=false
  if [[ $status == 429 ]]; then
    die 1 "still rate limited after 5 retries: nothing was submitted"
  fi
  id=""
  if [[ $status == 201 ]]; then
    id="$(jq -r '.submission_id | if type == "number" and . == floor and . >= 0 then . else empty end' "$scratch/answer.json" 2>/dev/null || true)"
  fi
  [[ $id =~ ^[0-9]+$ ]] ||
    die 1 "the submission answered $status$(detail "$scratch/answer.json") and may have been received: it is not sent again. Look at GET $api/puzzles/$puzzle/submissions first."

  today="$(date -u +%F)"
  line="$id $name $today"
  if ! append_submission "$line"; then
    echo "submitted, but $submissions_file could not be written; add this line to it: $line" >&2
    echo "SHA-256: $sha" >&2
    exit 1
  fi
  echo "submitted: submission $id"
  echo "SHA-256: $sha"
  echo "added to $submissions_file (not committed): $line"
  echo "next: scripts/submit-release.sh follow $game --submission $id"
}

# The file of $scratch/code.rs is pushed: origin/main has it unchanged, or,
# when main lacks it, the current branch's remote ref does.
check_pushed() { # check_pushed <path in the repository>
  local branch ref=refs/remotes/origin/main
  if git cat-file -e "$ref:$1" 2>/dev/null; then
    git cat-file blob "$ref:$1" | cmp -s - "$scratch/code.rs" ||
      die 1 "$1 differs from origin/main's: a frozen file never changes"
    return 0
  fi
  branch="$(git symbolic-ref -q --short HEAD || true)"
  ref="refs/remotes/origin/$branch"
  if [[ -n $branch ]] && git cat-file -e "$ref:$1" 2>/dev/null &&
    git cat-file blob "$ref:$1" | cmp -s - "$scratch/code.rs"; then
    return 0
  fi
  die 1 "$1 is not on a remote branch (origin/main or the current branch's): push it first"
}
recorded() { # recorded <submission id>
  [[ -f $submissions_file ]] &&
    awk -v id="$1" '!/^[[:space:]]*#/ && $1 == id { found = 1 } END { exit !found }' "$submissions_file"
}

append_submission() { # append_submission <line>
  if [[ ! -e $submissions_file ]]; then
    printf '%s\n' "# Submissions to CodinGame (ADR 0047): \"<submission id> <release or probe> <UTC date>\"." \
      >"$submissions_file" || return 1
  fi
  if [[ -s $submissions_file && -n $(tail -c 1 "$submissions_file") ]]; then
    echo >>"$submissions_file" || return 1
  fi
  printf '%s\n' "$1" >>"$submissions_file" || return 1
}

# --- follow and record ------------------------------------------------------

default_submission() {
  [[ -n $submission ]] && return 0
  [[ -f $submissions_file ]] || die 1 "no $submissions_file: name the submission with --submission"
  submission="$(awk '!/^[[:space:]]*#/ && NF >= 2 { last = $1 } END { print last }' "$submissions_file")"
  [[ $submission =~ ^[0-9]+$ ]] || die 1 "no submission in $submissions_file: name it with --submission"
}
check_same_submission() {
  [[ $p_sub == "$submission" ]] && return 0
  die 1 "/progress shows submission $p_sub, not $submission: another submission replaced it, and its final rank can no longer be read"
}

run_follow() {
  local deadline now errors=0 older=0 key last="" path="/puzzles/$puzzle/progress" shown
  default_submission
  deadline=$(($(now_epoch) + $(awk -v h="$max_hours" 'BEGIN { printf "%d", h * 3600 }')))
  while :; do
    request "$path" "$scratch/progress.json"
    if [[ $status == 000 || $status == 5?? || $status == 429 ]]; then
      errors=$((errors + 1))
      ((errors <= 5)) || die 1 "$api$path answered $status$(detail "$scratch/progress.json"), 6 times in a row"
      echo "$api$path answered $status$(detail "$scratch/progress.json"), trying again at the next poll" >&2
    else
      check_answer "$path" "$scratch/progress.json" 'type == "object"'
      errors=0
      read_progress
      if [[ $p_sub =~ ^[0-9]+$ ]] && ((p_sub < submission && older < 5)); then
        older=$((older + 1))
        echo "/progress still shows the older submission $p_sub, waiting for $submission" >&2
      else
        check_same_submission
      fi
      key="$p_pct $p_rank $p_league $p_lrank"
      if [[ $p_sub == "$submission" && $key != "$last" ]]; then
        last="$key"
        if [[ $p_league == - ]]; then
          shown="rank $p_rank of $p_total"
        else
          shown="$p_league, rank $p_lrank of $p_ltotal ($p_rank of $p_total overall)"
        fi
        echo "submission $submission: $p_pct%, $shown, score $p_score"
      fi
      if [[ $p_sub == "$submission" ]]; then
        ranking_ended && break
        saw_running=true
      fi
    fi
    now="$(now_epoch)"
    if ((now >= deadline)); then
      echo "stopped after $max_hours hours; the ranking has not ended. Resume with: scripts/submit-release.sh follow $game --submission $submission"
      return 0
    fi
    nap "$interval"
  done
  run_record
}

value="" rank_value="" games_value="" sha="" release=""
# Whether follow saw the ranking in progress: then, once it has ended, the games
# are those of the ranking and it ended today.
saw_running=false
# Builds the record of $submission: value, and its parts.
make_record() {
  local file path before="" page=0 query leader_raw lead score leader_score="" leader="" counts same how
  local counted skipped won vs_won vs_games today
  default_submission
  release=""
  [[ ! -f $submissions_file ]] ||
    release="$(awk -v id="$submission" '!/^[[:space:]]*#/ && $1 == id { name = $2 } END { print name }' "$submissions_file")"
  [[ -n $release ]] || die 1 "submission $submission is not in $submissions_file"
  [[ $release =~ ^[A-Za-z0-9][A-Za-z0-9._+-]*$ ]] || die 1 "submission $submission has no plain release name in $submissions_file"
  file=""
  for path in "games/$game/releases/$release.rs" "games/$game/probes/$release.rs"; do
    [[ ! -f $path ]] || file="$path"
  done
  [[ -n $file ]] || die 1 "no file $release.rs in games/$game/releases/ or games/$game/probes/"
  sha="$(sha256sum "$file" | cut -d' ' -f1)"

  must_get "/puzzles/$puzzle/progress" "$scratch/progress.json" 'type == "object"'
  read_progress
  check_same_submission
  ranking_ended || die 1 "the ranking of submission $submission has not ended (percentage $p_pct, in progress $p_running)"

  must_get "/puzzles/$puzzle/submissions/$submission" "$scratch/submission.json" '.code | type == "string"'
  # A file pasted on the website loses its final newline: only that may differ.
  same="$(jq -r --rawfile local "$file" 'def t: sub("[\r\n]+\\z"; "");
    if .code == $local then "yes" elif (.code | t) == ($local | t) then "newline" else "no" end' \
    "$scratch/submission.json")"
  [[ $same != no ]] ||
    die 1 "the code of submission $submission on CodinGame is not $file: the record would name the wrong release"
  if [[ $same == newline && $pasted == false ]]; then
    echo "note: CodinGame's code differs from $file by its final newline, as a pasted file does; if the owner pasted it, use --pasted" >&2
  fi

  must_get "/puzzles/$puzzle/leaderboard?limit=1" "$scratch/leaderboard.json" \
    '(.rows[0].nickname | type == "string") and (.rows[0].score | type == "number")'
  leader_raw="$(jq -c '.rows[0].nickname' "$scratch/leaderboard.json")"
  leader="$(jq -r "$clean_jq"' .rows[0].nickname | clean' "$scratch/leaderboard.json")"
  leader_score="$(score_text "$(jq -r '.rows[0].score' "$scratch/leaderboard.json")")"
  lead="$(jq -r '.rows[0].me == true or (.me.nickname != null and .me.nickname == .rows[0].nickname)' "$scratch/leaderboard.json")"
  [[ $p_rank != 1 ]] || lead=true

  : >"$scratch/battles.jsonl"
  while :; do
    query="submission=$submission&limit=100"
    [[ -z $before ]] || query+="&before=$before"
    must_get "/puzzles/$puzzle/battles?$query" "$scratch/page.json" '.battles | type == "array"'
    jq -c '.battles[]' "$scratch/page.json" >>"$scratch/battles.jsonl"
    before="$(jq -r '.next_before // empty' "$scratch/page.json")"
    [[ -n $before ]] || break
    [[ $before =~ ^[0-9]+$ ]] || die 1 "a next_before of the battles is not a number"
    page=$((page + 1))
    ((page < 1000)) || die 1 "more than 1000 battle pages; stopping"
  done
  # Counted: done, with our position. Won: we are first, alone.
  counts="$(jq -rs --argjson leader "$leader_raw" '
    unique_by(.game_id) as $all
    | [$all[] | select(.done == true and .my_position != null)] as $c
    | def won: .my_position == 0 and ([.players[] | select(.me != true and .position == 0)] | length) == 0;
      def vs: any(.players[]; .me != true and .nickname == $leader);
    [($c | length), ($all | length) - ($c | length), ([$c[] | select(won)] | length),
     ([$c[] | select(vs and won)] | length), ([$c[] | select(vs)] | length)] | map(tostring) | join(" ")' \
    "$scratch/battles.jsonl" 2>/dev/null)" || die 1 "a battle of submission $submission is malformed"
  read -r counted skipped won vs_won vs_games <<<"$counts"
  ((counted > 0)) || die 1 "submission $submission has no finished ranking game to count"
  ((skipped == 0)) || echo "not counted: $skipped battles unfinished or without our position" >&2

  score="$(score_text "$p_score")"
  rank_value="$(rank_text), score $score"
  [[ $lead == true ]] || rank_value+=" (leader $leader_score)"
  today="$(date -u -d "@$(now_epoch)" +%F)"
  if [[ $saw_running == true ]]; then
    rank_value+=", ranking ended $today"
    games_value="$won of its $counted ranking games won"
  else
    rank_value+=", read $today, after its ranking ended"
    games_value="$won of the $counted games it had played by then won"
  fi
  [[ $lead == true ]] || games_value+=", $vs_won of $vs_games against $leader"
  how="submitted through the API on the owner's approval"
  [[ $pasted == false ]] || how="pasted by the owner"
  value="$rank_value: $how (submission $submission, SHA-256 $sha); $games_value"
}

front_matter() { # front_matter <entry file>: "<line number>:<line>" of its header
  awk 'NR == 1 { if ($0 != "---") exit; next } $0 == "---" { exit } { print NR ":" $0 }' "$1"
}
header_value() { # header_value <entry file> <key>
  front_matter "$1" | sed -n "s/^[0-9]*:$2:[[:space:]]*//p" | head -n 1
}
holds_rank() { # holds_rank <cg_rank value as written>
  local v="$1"
  v="${v#[\"\']}"
  v="${v%[\"\']}"
  case "$v" in
    "" | none | "not reported" | "shipped in "*) return 1 ;;
  esac
}

entry_file=""
find_entry() { # sets entry_file
  local files=() ranked=() f n="$entry"
  if [[ $release =~ ^$game-e([0-9]+)- ]]; then
    [[ -z $n ]] || ((10#${n#E} == 10#${BASH_REMATCH[1]})) ||
      die 1 "--entry $n is not the entry in the probe's name, E${BASH_REMATCH[1]}"
    n="E${BASH_REMATCH[1]}"
  fi
  if [[ -n $n ]]; then
    files=("games/$game/journal/$n"-*.md)
    [[ ${#files[@]} == 1 && -f ${files[0]} ]] || die 1 "no single entry $n in games/$game/journal/"
    entry_file="${files[0]}"
    if [[ ! $release =~ ^$game-e[0-9]+- ]]; then
      f="$(header_value "$entry_file" release)"
      [[ $f == "$release" || $f == "\"$release\"" ]] || die 1 "$entry_file is not an entry of $release (release: $f)"
      f="$(header_value "$entry_file" shipped_with)"
      [[ -z $f ]] || die 1 "$entry_file shipped with $f: the rank of $release goes in that entry"
    fi
    return 0
  fi
  for f in "games/$game/journal"/E*.md; do
    [[ -f $f ]] || continue
    n="$(header_value "$f" release)"
    [[ $n == "$release" || $n == "\"$release\"" ]] || continue
    [[ -z "$(header_value "$f" shipped_with)" ]] || continue
    files+=("$f")
    if holds_rank "$(header_value "$f" cg_rank)"; then ranked+=("$f"); fi
  done
  if ((${#ranked[@]} == 1)); then
    entry_file="${ranked[0]}"
  elif ((${#ranked[@]} == 0 && ${#files[@]} == 1)); then
    entry_file="${files[0]}"
  else
    ((${#files[@]} > 0)) || die 1 "no entry of games/$game/journal/ has release: $release; name one with --entry"
    printf '%s\n' "${files[@]}" >&2
    die 1 "several entries have release: $release (above); name one with --entry ENNN"
  fi
}

yaml_escape() { # yaml_escape <text>: for a double-quoted scalar
  local t="${1//\\/\\\\}"
  printf '%s' "${t//\"/\\\"}"
}

write_record() {
  local numbered n old next new inner
  find_entry
  numbered="$(front_matter "$entry_file" | grep -m 1 '^[0-9]*:cg_rank:' || true)"
  [[ -n $numbered ]] || die 1 "$entry_file has no cg_rank in its header"
  n="${numbered%%:*}"
  old="${numbered#*:cg_rank:}"
  old="${old#"${old%%[![:space:]]*}"}"
  next="$(sed -n "$((n + 1))p" "$entry_file")"
  [[ $next != [[:space:]]* ]] || die 1 "the cg_rank of $entry_file spans several lines: edit it by hand"
  new="$(yaml_escape "$value")"
  if holds_rank "$old"; then
    if [[ $old == *"submission $submission"[!0-9]* ]]; then
      die 1 "$entry_file already records submission $submission: $old"
    fi
    if [[ $append == false ]]; then
      echo "existing: $old" >&2
      echo "new: $value" >&2
      die 1 "$entry_file already holds a rank (both above); --append keeps it and puts the new one first"
    fi
    # The old text as it is written, so that nothing of it is lost.
    case "$old" in
      \"*\") inner="${old:1:${#old}-2}" ;;
      \'*\')
        inner="${old:1:${#old}-2}"
        inner="$(yaml_escape "${inner//\'\'/\'}")"
        ;;
      \"* | \'*) die 1 "the cg_rank of $entry_file cannot be read: edit it by hand" ;;
      *) inner="$(yaml_escape "$old")" ;;
    esac
    new="$new; before that: $inner"
  fi
  {
    head -n "$((n - 1))" "$entry_file"
    printf 'cg_rank: "%s"\n' "$new"
    tail -n "+$((n + 1))" "$entry_file"
  } >"$scratch/entry"
  # Beside the entry, then renamed: an interrupted write leaves it whole.
  cp -p "$entry_file" "$entry_file.new"
  cat "$scratch/entry" >"$entry_file.new"
  mv "$entry_file.new" "$entry_file"
  echo "written: cg_rank of $entry_file"
  scripts/results-tables.sh --write --game "$game" ||
    die 1 "cg_rank is written, but the tables are not: fix what is named above and run scripts/results-tables.sh --write"
}

run_record() {
  make_record
  printf '%s\n' "$value"
  [[ $write == false ]] || write_record
  echo "left to do by hand: the roadmap's \"Ongoing\" row if the league or a milestone changed; commit the record with the next experiment's pull request"
}

"run_$cmd"
