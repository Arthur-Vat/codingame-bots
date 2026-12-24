#!/usr/bin/env bash
# Keeps one archive of arena games per game, as the workflow artifact
# arena-games-<game> (ADR 0031): the records of the league and SPRT samples
# (ADR 0027), each checked by studio-archive, with an index. The workflow
# .github/workflows/archive.yml runs the modes below.
#
# Usage:
#   scripts/arena-archive.sh plan
#   scripts/arena-archive.sh gather GAME WORK_DIR
#   scripts/arena-archive.sh prune GAME KEEP_ID
#   scripts/arena-archive.sh site OUT_DIR
#
# plan: decides the games to archive and writes `games=<JSON array>` and
# `adding=<true|false>` to $GITHUB_OUTPUT (and stdout). For EVENT_NAME push
# (to main), the games whose release files the commit HEAD adds, with
# adding=true; none, and a notice, when no release was added. For a run by
# hand (workflow_dispatch) with GAME_INPUT, just that game (a folder of
# games/); with LEAGUE_RUN too, the run of a nightly league whose sample is
# added (below), adding=true; LEAGUE_RUN without GAME_INPUT is an error.
# Otherwise (schedule, by hand) every game, adding=false. Run in a checkout of
# two commits.
#
# gather: builds the next archive of GAME in WORK_DIR/archive from the inputs
# it downloads to WORK_DIR/inputs/<kind>-<id>, each unzipped into a folder of
# its own:
#   0-archive     the current archive, the newest unexpired arena-games-GAME;
#                 failing to download it fails the step
#   league-<id>   when adding (ADDING=true): the latest unexpired league
#                 sample league-game-records-GAME of the merged pull request
#                 of HEAD_SHA (ADR 0038, decision 9); or, when LEAGUE_RUN is
#                 set, the one of that run, which is the nightly league that
#                 first played the release (ADR 0049, decision 7). A game
#                 with a nightly league (LEAGUE_NIGHTLY=true in its
#                 evaluation.env) plays no league on the pull request, so
#                 none is looked for there
#   sprt-<id>     when adding, and LEAGUE_RUN is not set: the latest
#                 unexpired SPRT sample game-records-GAME of the same pull
#                 request
# (<id> is the id of the workflow run that kept the sample.) A sample that is
# missing is a notice, never a failure. Without a
# current archive, the archive is built from the release's samples only.
# then runs ARCHIVE_TOOL (studio-archive) over them. It writes upload, added
# and total to $GITHUB_OUTPUT and a line to $GITHUB_STEP_SUMMARY. upload is
# true when the archive has more games than the current one, or when the
# current one expires in less than 30 days; else false. Nothing is deleted.
#
# prune: deletes every arena-games-GAME artifact but KEEP_ID, the one just
# uploaded. Refuses an empty or non-numeric KEEP_ID, and a KEEP_ID that is
# not listed after 5 tries, ARCHIVE_LIST_WAIT (10) seconds apart. With DRY_RUN=true (the default) it only prints what it would
# delete.
#
# site: collects the archives for the site (ADR 0031, decision 5), read-only:
# it deletes and uploads nothing. For each game of the repository (as for
# plan), lists the artifacts called exactly arena-games-<game> (never the
# dry-run copies), keeps the newest unexpired one, downloads each into a
# folder of its own, and runs ARCHIVE_TOOL --out OUT_DIR over the folders (no --game): OUT_DIR
# then holds index.json and records/<id>.json of every game, as the Pages
# build publishes them under arena-games/. OUT_DIR is relative to where the
# script is called from, must not exist or must be empty, and is not touched
# when there is no archive: then a warning annotation is printed and the exit
# status is 0. A failed listing, download or tool fails the step.
#
# Environment: REPO (owner/name) and GH_TOKEN for the gh CLI; DRY_RUN
# (default true, prune only); ARCHIVE_TOOL (gather, site); ADDING and HEAD_SHA
# (gather, when adding; HEAD_SHA is not needed with LEAGUE_RUN); LEAGUE_RUN
# (the id of a workflow run; gather, plan); EVENT_NAME, GAME_INPUT (plan);
# LEAGUE_NIGHTLY (gather; read from the game's evaluation.env when not set); NOW (unix seconds,
# default: now; for tests); GITHUB_OUTPUT and GITHUB_STEP_SUMMARY, written
# only when set. Needs gh, jq and unzip.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
# Paths given on the command line are relative to here.
caller="$PWD"
cd "$here/.."

# A refresh is due when the current archive expires in less than this.
refresh_seconds=$((30 * 24 * 3600))

usage() {
  sed -n '/^# Usage:/,/^# plan:/p' "$0" | sed '$d;s/^# \{0,1\}//' >&2
  exit 2
}

die() {
  echo "::error title=Arena archive::$*"
  exit 1
}

notice() { echo "::notice title=Arena archive::$*"; }
warning() { echo "::warning title=Arena archive::$*"; }

# Appends a line to the file named by the variable, when it is set.
emit() { # emit <variable name> <line>
  local file="${!1:-}"
  if [[ -n $file ]]; then
    printf '%s\n' "$2" >>"$file"
  fi
}

valid_game() { [[ ${1-} =~ ^[A-Za-z0-9_-]+$ ]]; }

# Prints games=<JSON array> of every game of the repository: the folders
# directly under games/ with a plain name, sorted.
all_games() {
  local dir id json=""
  for dir in games/*/; do
    [[ -d $dir ]] || continue
    id="$(basename "$dir")"
    valid_game "$id" || continue
    json+="\"$id\","
  done
  echo "games=[${json%,}]"
}

# Prints the artifacts called <name> of the repository as a JSON array. The
# listing is paginated, and holds expired artifacts too (expired: true).
list_artifacts() { # list_artifacts <name>
  gh api --paginate "repos/$REPO/actions/artifacts?name=$1&per_page=100" | jq -s '[.[].artifacts[]]'
}

# Downloads the artifact <id> to <work>/zips and unzips it into the new
# folder <dir>. Info-ZIP refuses paths that leave the folder.
download() { # download <work> <artifact id> <dir>
  local zip="$1/zips/$2.zip"
  mkdir -p "$1/zips" "$3"
  if ! gh api "repos/$REPO/actions/artifacts/$2/zip" >"$zip"; then
    die "cannot download artifact $2"
  fi
  if ! unzip -q -d "$3" "$zip"; then
    die "cannot unzip artifact $2"
  fi
}

# ---- plan --------------------------------------------------------------

mode_plan() {
  local scopes list="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/arena-archive-added"
  local -a files=()
  case ${EVENT_NAME:-} in
    push)
      # HEAD is the commit pushed to main, HEAD^1 its parent. NUL-separated:
      # git quotes the odd file names otherwise. Written to a file first: a
      # process substitution would hide a failure of git, and no files would
      # then mean no release.
      if ! git diff -z --name-only --diff-filter=A --no-renames HEAD^1 HEAD -- 'games/*/releases/*.rs' >"$list"; then
        die "git diff failed; the added releases are unknown"
      fi
      mapfile -d '' -t files <"$list"
      rm -f "$list"
      scopes="$("$here/ci-scopes.sh" sprt -- "${files[@]}")" || die "scripts/ci-scopes.sh failed"
      if [[ $scopes == 'games=[]' ]]; then
        notice "no release added: nothing to archive"
      fi
      emit GITHUB_OUTPUT "$scopes"
      emit GITHUB_OUTPUT "adding=true"
      echo "$scopes"
      echo "adding=true"
      ;;
    schedule | workflow_dispatch)
      local game="${GAME_INPUT:-}" run="${LEAGUE_RUN:-}" adding=false
      if [[ -n $run && -z $game ]]; then
        die "league_run needs a game"
      fi
      if [[ -n $game ]]; then
        [[ ${EVENT_NAME:-} == workflow_dispatch ]] || die "a game input only comes with a run by hand"
        if ! valid_game "$game" || [[ ! -d games/$game ]]; then
          die "'$game' is not a game of this repository"
        fi
        if [[ -n $run ]]; then
          [[ $run =~ ^[0-9]+$ ]] || die "league_run must be the number of a workflow run, not '$run'"
          adding=true
        fi
        scopes="games=[\"$game\"]"
      else
        scopes="$(all_games)"
      fi
      emit GITHUB_OUTPUT "$scopes"
      emit GITHUB_OUTPUT "adding=$adding"
      echo "$scopes"
      echo "adding=$adding"
      ;;
    *)
      die "unexpected event '${EVENT_NAME:-}'"
      ;;
  esac
}

# ---- gather ------------------------------------------------------------

# Every command substitution below ends in `|| return 1`: these functions run
# inside `$(...) || ...`, where set -e is off, and an API failure must not
# pass for "nothing found".

# Prints the id of the unexpired artifact <name> of the run <run id>, or
# nothing.
run_artifact() { # run_artifact <run id> <name>
  gh api "repos/$REPO/actions/runs/$1/artifacts?name=$2&per_page=100" |
    jq -r '[.artifacts[] | select(.expired | not)] | sort_by(.created_at) | last | .id // empty' || return 1
}

# Prints the branch of the merged pull request of the commit $HEAD_SHA, from a
# branch of this repository, or nothing.
merged_pull_branch() {
  gh api "repos/$REPO/commits/$HEAD_SHA/pulls?per_page=100" |
    jq -r --arg sha "$HEAD_SHA" --arg repo "$REPO" \
      '[.[] | select(.merge_commit_sha == $sha and ((.head.repo.full_name // "") == $repo))] | first | .head.ref // empty' || return 1
}

# The sample to add: prints the artifact id and the run id, space separated,
# or nothing and the reason on stderr. The sprt.yml workflow keeps both the
# SPRT's sample (game-records-GAME) and the league's (league-game-records-GAME)
# in its runs on a pull request. The last commit of a pull request is often a
# journal one, whose run reused the cached result and uploaded no sample: the
# runs of the pull request's branch are searched, newest first, for the first
# that kept one.
pull_request_sample() { # pull_request_sample <artifact name>
  local branch runs run id
  branch="$(merged_pull_branch)" || return 1
  if [[ -z $branch ]]; then
    echo "no pull request of this repository was merged as $HEAD_SHA" >&2
    return 0
  fi
  if [[ ! $branch =~ ^[A-Za-z0-9._/-]+$ ]]; then
    echo "the pull request's branch '$branch' has an unsupported name" >&2
    return 0
  fi
  # Runs of this repository's branch only: a fork may use the same name.
  runs="$(gh api --paginate "repos/$REPO/actions/workflows/sprt.yml/runs?branch=$branch&event=pull_request&per_page=100" |
    jq -s -r --arg repo "$REPO" \
      '[.[].workflow_runs[] | select((.head_repository.full_name // "") == $repo)] | sort_by(.created_at) | reverse | .[].id')" || return 1
  if [[ -z $runs ]]; then
    echo "the branch $branch has no SPRT run" >&2
    return 0
  fi
  while read -r run; do
    [[ -n $run ]] || continue
    id="$(run_artifact "$run" "$1")" || return 1
    if [[ -n $id ]]; then
      echo "$id $run"
      return 0
    fi
  done <<<"$runs"
  echo "no SPRT run of the branch $branch has an unexpired $1 sample (the result was reused from the cache, or the samples expired)" >&2
}

mode_gather() {
  local game="${1-}" work="${2-}"
  valid_game "$game" || usage
  [[ -n $work ]] || usage
  : "${REPO:?set REPO to owner/name}"
  : "${ARCHIVE_TOOL:?set ARCHIVE_TOOL to the studio-archive binary}"
  local adding="${ADDING:-false}" league_run="${LEAGUE_RUN:-}"
  if [[ -n $league_run ]]; then
    [[ $league_run =~ ^[0-9]+$ ]] || die "LEAGUE_RUN is not the number of a workflow run"
  elif [[ $adding == true ]]; then
    : "${HEAD_SHA:?set HEAD_SHA to the commit that added the release}"
    [[ $HEAD_SHA =~ ^[0-9a-f]{40}$ ]] || die "HEAD_SHA is not a commit"
  fi
  # A game with a nightly league has no league on its release's pull request.
  local nightly="${LEAGUE_NIGHTLY:-}"
  if [[ -z $nightly && -f games/$game/evaluation.env ]]; then
    nightly="$(sed -n 's/^LEAGUE_NIGHTLY=//p' "games/$game/evaluation.env" | head -n 1)"
  fi
  local now="${NOW:-$(date +%s)}"
  if [[ -e $work/inputs || -e $work/archive ]]; then
    die "$work is not fresh"
  fi
  mkdir -p "$work/inputs"

  # 1. The current archive: the newest unexpired one.
  local listing current cur_id="" cur_expires="" cur_expires_epoch=0
  listing="$(list_artifacts "arena-games-$game")"
  current="$(jq -c '[.[] | select(.expired | not)] | sort_by(.created_at) | last // empty' <<<"$listing")"
  if [[ -n $current ]]; then
    cur_id="$(jq -r '.id' <<<"$current")"
    cur_expires="$(jq -r '.expires_at // ""' <<<"$current")"
    if [[ -n $cur_expires ]]; then
      cur_expires_epoch="$(jq -r 'sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601' <<<"\"$cur_expires\"")"
    fi
    # 2. Never build a new archive without the current one.
    download "$work" "$cur_id" "$work/inputs/0-archive"
    [[ -f $work/inputs/0-archive/index.json ]] || die "the current archive $cur_id has no index.json"
  fi

  # 3. The samples of the release: the league's and the SPRT's. The nightly
  # league's run gives the league's sample alone; a release of a game with a
  # nightly league has its SPRT sample alone when it is published.
  if [[ -n $league_run ]]; then
    local lid
    lid="$(run_artifact "$league_run" "league-game-records-$game")" || die "$game: the league sample lookup failed"
    if [[ -n $lid ]]; then
      download "$work" "$lid" "$work/inputs/league-$league_run"
    else
      notice "$game: no league sample added: run $league_run has no unexpired league-game-records-$game artifact"
    fi
  elif [[ $adding == true ]]; then
    local kind label name sample id run
    for kind in league sprt; do
      if [[ $kind == league && $nightly == true ]]; then
        notice "$game: no league sample added: its league plays at night, and the night that first plays the release adds the sample"
        continue
      fi
      if [[ $kind == league ]]; then
        name="league-game-records-$game"
        label=league
      else
        name="game-records-$game"
        label=SPRT
      fi
      sample="$(pull_request_sample "$name" 2>"$work/$kind-why")" || die "$game: the $label sample lookup failed: $(cat "$work/$kind-why")"
      if [[ -n $sample ]]; then
        read -r id run <<<"$sample"
        download "$work" "$id" "$work/inputs/$kind-$run"
      else
        notice "$game: no $label sample added: $(cat "$work/$kind-why")"
      fi
    done
  fi

  # 4. The tool checks every record and writes the archive, or nothing.
  local -a inputs=()
  mapfile -t inputs < <(find "$work/inputs" -mindepth 1 -maxdepth 1 -type d | LC_ALL=C sort)
  if ((${#inputs[@]} == 0)); then
    notice "$game: nothing to archive: no current archive and no samples"
    emit GITHUB_OUTPUT "upload=false"
    emit GITHUB_OUTPUT "added=0"
    emit GITHUB_OUTPUT "total=0"
    emit GITHUB_STEP_SUMMARY "$game: no games to archive; upload: false"
    return 0
  fi
  "$ARCHIVE_TOOL" --game "$game" --out "$work/archive" "${inputs[@]}" || die "$game: studio-archive failed; nothing is uploaded or deleted"
  [[ -f $work/archive/index.json ]] || die "$game: studio-archive wrote no index.json"

  # 5. Upload when there is something new or the current archive is near its end.
  local total before=0 added upload=false line
  total="$(jq '.rows | length' "$work/archive/index.json")"
  if [[ -n $cur_id ]]; then
    before="$(jq '.rows | length' "$work/inputs/0-archive/index.json")"
  fi
  added=$((total - before))
  if ((total > before)); then
    upload=true
  elif [[ -n $cur_id ]] && ((cur_expires_epoch - now < refresh_seconds)); then
    upload=true
  fi
  if ((total == 0)); then
    upload=false
  fi
  line="$game: $total games ($added added); "
  if [[ -n $cur_id ]]; then
    line+="current archive expires ${cur_expires%%T*}"
  else
    line+="no current archive"
  fi
  line+="; upload: $upload"
  echo "$line"
  emit GITHUB_STEP_SUMMARY "$line"
  emit GITHUB_OUTPUT "upload=$upload"
  emit GITHUB_OUTPUT "added=$added"
  emit GITHUB_OUTPUT "total=$total"
}

# ---- prune -------------------------------------------------------------

mode_prune() {
  local game="${1-}" keep="${2-}" dry_run="${DRY_RUN:-true}"
  valid_game "$game" || usage
  : "${REPO:?set REPO to owner/name}"
  [[ $keep =~ ^[0-9]+$ ]] || die "prune needs the numeric id of the artifact to keep, not '$keep'"
  local ids id deleted=0 try
  # The artifact just uploaded must be listed, or something is wrong. GitHub's
  # list can be a little behind, so it is read again a few times.
  for ((try = 1; ; try++)); do
    ids="$(list_artifacts "arena-games-$game" | jq -r '.[] | [.id, (.expired | tostring)] | @tsv')"
    if awk -v keep="$keep" '$1 == keep { found = 1 } END { exit !found }' <<<"$ids"; then break; fi
    ((try < 5)) ||
      die "$game: artifact $keep to keep is not among the arena-games-$game artifacts; nothing is deleted"
    echo "$game: artifact $keep is not listed yet (try $try of 5)"
    sleep "${ARCHIVE_LIST_WAIT:-10}"
  done
  while IFS=$'\t' read -r id expired; do
    [[ -n $id && $id != "$keep" ]] || continue
    # An expired artifact is gone already.
    if [[ $expired == true ]]; then
      continue
    fi
    if [[ $dry_run == true ]]; then
      echo "$game: would delete artifact $id (dry run)"
    else
      gh api -X DELETE "repos/$REPO/actions/artifacts/$id" >/dev/null
      echo "$game: deleted artifact $id"
    fi
    deleted=$((deleted + 1))
  done <<<"$ids"
  echo "$game: kept artifact $keep; $deleted other(s) $([[ $dry_run == true ]] && echo 'would be deleted' || echo deleted)"
}

# ---- site --------------------------------------------------------------

# Prints "<name> <id>" for the newest unexpired archive of each game: the
# artifacts called exactly arena-games-<game>, so never the dry-run copies. The
# games are those of the repository (as for plan), and each is listed by name:
# the repository holds many other artifacts, which are never listed.
site_archives() {
  local scopes games game id
  scopes="$(all_games)" || return 1
  games="$(jq -r '.[]' <<<"${scopes#games=}")" || return 1
  while read -r game; do
    [[ -n $game ]] || continue
    valid_game "$game" || continue
    id="$(list_artifacts "arena-games-$game" |
      jq -r --arg name "arena-games-$game" \
        '[.[] | select((.expired | not) and .name == $name)] | sort_by(.created_at) | last | .id // empty')" || return 1
    if [[ -n $id ]]; then
      echo "arena-games-$game $id"
    fi
  done <<<"$games"
}

mode_site() {
  local out="${1-}"
  [[ -n $out ]] || usage
  : "${REPO:?set REPO to owner/name}"
  : "${ARCHIVE_TOOL:?set ARCHIVE_TOOL to the studio-archive binary}"
  [[ $out == /* ]] || out="$caller/$out"
  local archives name id
  archives="$(site_archives)" || die "cannot list the artifacts of $REPO"
  if [[ -z $archives ]]; then
    echo "::warning title=Arena games::no arena games archive is published yet: the site has no arena games"
    return 0
  fi
  local work
  work="$(mktemp -d)"
  # shellcheck disable=SC2064 # the folder is fixed now
  trap "rm -rf '$work'" EXIT
  local -a inputs=()
  while read -r name id; do
    [[ -n $name ]] || continue
    download "$work" "$id" "$work/inputs/$name"
    inputs+=("$work/inputs/$name")
  done <<<"$archives"
  "$ARCHIVE_TOOL" --out "$out" "${inputs[@]}" || die "studio-archive failed; the site has no arena games"
  notice "the site has the arena games of ${#inputs[@]} archive(s): $(cut -d' ' -f1 <<<"$archives" | paste -sd, -)"
}

# ---- main --------------------------------------------------------------

(($# >= 1)) || usage
mode="$1"
shift
case $mode in
  plan) mode_plan ;;
  gather) mode_gather "$@" ;;
  prune) mode_prune "$@" ;;
  site) mode_site "$@" ;;
  *) usage ;;
esac
