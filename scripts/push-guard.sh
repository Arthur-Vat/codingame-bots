#!/usr/bin/env bash
# PreToolUse hook of Claude's sessions (.claude/settings.json) for the Bash
# tool. Refuses a `git push` to a branch whose SPRT is running: any push
# cancels it, and even a Markdown-only one restarts it (CLAUDE.md, hard
# rules). A fix to the bot under test is the exception: the assignment
# SPRT_RESTART=1 directly before the `git` word lets that push through.
#
# It runs before every Bash command, so it leaves at once, without git or
# network, when the command holds no `git ... push` (plain, `git -C DIR`,
# `git -c k=v`, chained, in `bash -c`, `eval` or a heredoc). The command is
# only read, never evaluated. For each destination branch (from the refspecs,
# else the current branch of the directory pushed from: -C, a preceding cd,
# else the hook's cwd), it asks GitHub for the runs of sprt.yml that are not
# completed. sprt.yml also runs on pull requests without a release, so a run
# counts only if its head commit adds games/*/releases/*.rs since its merge
# base with origin/main, or is not known locally.
#
# Limits:
# - a shell variable, a substitution or a pattern that stands for a refspec or
#   a directory cannot be resolved: the current branch of the directory known
#   so far is checked, and nothing more;
# - the branch and directory are those at the time of the hook: a `git
#   checkout` earlier in the same command is not followed;
# - text such as `echo git push` counts as a push: it costs a lookup and is
#   refused only if an SPRT really runs (or the lookup fails);
# - aliases, scripts and pushes through GitHub's API are not seen;
# - a run queued after the lookup is not seen.
#
# Reads the hook's JSON (.tool_input.command, .cwd) from stdin. Exits 0 to
# allow; exits 2 with the reason on stderr to refuse. It refuses too when it
# cannot tell (no jq, unreadable input, failed lookup, over 15 s). Needs jq,
# git and gh. For the tests, PUSH_GUARD_GH names another program and
# PUSH_GUARD_SECONDS a shorter limit than 15.
#
# Usage: scripts/push-guard.sh < hook-input.json
set -euo pipefail

way_through="To push anyway (a fix to the bot under test), put SPRT_RESTART=1 directly before git push in the command."

refuse() {
  echo "Push refused: $1" >&2
  exit 2
}

# Any other failure must refuse too: Claude Code runs the command unless a hook
# exits with 2.
# shellcheck disable=SC2154 # rc is assigned inside the trap
trap 'rc=$?; if ((rc != 0 && rc != 2)); then echo "Push refused: the push guard failed (status $rc). $way_through" >&2; exit 2; fi' EXIT

command -v jq >/dev/null || refuse "jq is missing, so the command cannot be read"
input="$(cat)"
# The trailing x keeps the newlines at the end, which $(...) would strip.
cmd="$(jq -j '(.tool_input.command | if type == "string" then . else error("no command") end), "x"' <<<"$input" 2>/dev/null)" ||
  refuse "the hook input is unreadable"
cmd="${cmd%x}"
[[ $cmd == *git*push* ]] || exit 0
start_dir="$(jq -r '.cwd // "" | tostring' <<<"$input" 2>/dev/null)" || refuse "the hook input is unreadable"
[[ -n $start_dir ]] || start_dir="$PWD"

gh_bin="${PUSH_GUARD_GH:-gh}"
limit="${PUSH_GUARD_SECONDS:-15}"
[[ $limit =~ ^([1-9]|1[0-5])$ ]] || limit=15
LC_ALL=C
export LC_ALL

# Splits a shell script, read from stdin, into one line per item: "W<word>"
# (quotes removed, newlines turned into spaces), "S" (end of a command), "("
# and ")" (subshells). Redirections are dropped. Heredoc bodies and quoted
# substitutions are split as scripts of their own, inside "(" ")".
tokenize() {
  awk '
    function end_word() {
      if (have) {
        if (skip) skip = 0
        else {
          sub(/\n+$/, "", word) # from a quote left open
          gsub(/\n/, " ", word)
          print "W" word
        }
      }
      word = ""
      have = 0
    }
    function nested(text, level) {
      print "("
      scan(text, level)
      print ")"
    }
    function flush_later(base, level,    i) {
      for (i = base + 1; i <= nlater; i++) nested(later[i], level)
      nlater = base
    }
    function scan(s, level,    n, i, j, c, d, q, base, nh, hd, dash, h, delim, body, line, stripped) {
      if (level > 4) return
      n = length(s)
      base = nlater
      nh = 0
      word = ""
      have = 0
      skip = 0
      i = 1
      while (i <= n) {
        c = substr(s, i, 1)
        d = substr(s, i + 1, 1)
        if (c == "\\") {
          if (d != "\n") {
            word = word d
            have = 1
          }
          i += 2
        } else if (c == "\047") {
          j = index(substr(s, i + 1), "\047")
          if (j == 0) j = n - i + 1
          word = word substr(s, i + 1, j - 1)
          have = 1
          i += j + 1
        } else if (c == "$" && d == "\047") {
          for (i += 2; i <= n && substr(s, i, 1) != "\047"; i++) {
            if (substr(s, i, 1) == "\\") i++
            word = word substr(s, i, 1)
          }
          have = 1
          i++
        } else if (c == "\"") {
          q = ""
          for (i++; i <= n && substr(s, i, 1) != "\""; i++) {
            c = substr(s, i, 1)
            if (c == "\\" && index("\"\\$`\n", substr(s, i + 1, 1))) {
              i++
              c = substr(s, i, 1)
              if (c == "\n") continue
            }
            q = q c
          }
          i++
          word = word q
          have = 1
          if (index(q, "$(") || index(q, "`")) {
            stripped = q
            gsub(/\$\(|`/, "\n", stripped)
            gsub(/\)/, "\n", stripped)
            later[++nlater] = stripped
          }
        } else if (c == "#" && !have) {
          while (i <= n && substr(s, i, 1) != "\n") i++
        } else if (c == " " || c == "\t" || c == "\r") {
          end_word()
          i++
        } else if (c == "<" || c == ">" || (c == "&" && d == ">")) {
          if (word ~ /^[0-9]+$/) {
            word = ""
            have = 0
          }
          end_word()
          if (c == "<" && d == "<" && substr(s, i + 2, 1) != "<") {
            i += 2
            dash = 0
            if (substr(s, i, 1) == "-") {
              dash = 1
              i++
            }
            while (substr(s, i, 1) == " " || substr(s, i, 1) == "\t") i++
            delim = ""
            while (i <= n && !index(" \t\n;&|<>()", substr(s, i, 1))) {
              c = substr(s, i, 1)
              if (c != "\047" && c != "\"" && c != "\\") delim = delim c
              i++
            }
            if (delim != "") {
              hd[++nh] = delim
              hd[nh, "dash"] = dash
            }
          } else {
            while (i <= n && index("<>&|", substr(s, i, 1))) i++
            skip = 1
          }
        } else if (index("\n;&|()`", c)) {
          end_word()
          skip = 0
          print (c == "(" || c == ")") ? c : "S"
          i++
          flush_later(base, level + 1)
          if (c == "\n" && nh > 0) {
            for (h = 1; h <= nh; h++) {
              body = ""
              while (i <= n) {
                j = index(substr(s, i), "\n")
                if (j == 0) j = n - i + 2
                line = substr(s, i, j - 1)
                i += j
                stripped = line
                if (hd[h, "dash"]) sub(/^\t+/, "", stripped)
                if (stripped == hd[h]) break
                body = body line "\n"
              }
              nested(body, level + 1)
            }
            nh = 0
          }
        } else {
          word = word c
          have = 1
          i++
        }
      }
      end_word()
      print "S"
      flush_later(base, level + 1)
    }
    { text = text $0 "\n" }
    END { scan(text, 0) }
  '
}

# Sets `resolved` to directory $2 as seen from directory $1, and returns 1 when
# it cannot be resolved (a variable, a substitution, a pattern).
resolve_dir() {
  local path="$2"
  # shellcheck disable=SC2088 # the tilde is matched as text
  [[ $path == '~' || $path == '~/'* ]] && path="${HOME:-}${path:1}"
  case $path in
    '' | '~'* | - | *'$'* | *'`'* | *'*'* | *'?'* | *'['* | *'{'*) return 1 ;;
  esac
  [[ $path == /* ]] || path="$1/$path"
  resolved="$path"
}

# Sets `repo` to owner/name of the origin remote of directory $1.
repo_of() {
  local url
  repo=Arthur-Vat/codingame-bots
  url="$(git -C "$1" remote get-url origin 2>/dev/null)" || return 0
  url="${url%/}"
  url="${url%.git}"
  if [[ $url != file:* && ($url == *://* || $url == *@*:*) && $url =~ ([^/:]+)/([^/:]+)$ ]]; then
    repo="${BASH_REMATCH[1]}/${BASH_REMATCH[2]}"
  fi
}

# Whether the run of head commit $2 is an SPRT, as seen from directory $1: true
# too when that cannot be told.
is_sprt() {
  local base added
  git -C "$1" cat-file -e "$2^{commit}" 2>/dev/null || return 0
  base="$(git -C "$1" merge-base origin/main "$2" 2>/dev/null)" || return 0
  added="$(git -C "$1" diff --name-only --no-renames --diff-filter=A "$base" "$2" -- 'games/*/releases/*.rs' 2>/dev/null)" || return 0
  [[ -n $added ]]
}

declare -A checked=()

# check_branch DIR BRANCH: refuses if an SPRT runs on BRANCH.
check_branch() {
  local dir="$1" branch="$2" query json runs id sha left
  repo_of "$dir"
  [[ -z ${checked["$repo $branch"]:-} ]] || return 0
  checked["$repo $branch"]=1
  query="$(jq -rn --arg b "$branch" '$b | @uri')"
  left=$((limit - SECONDS))
  ((left > 0)) || refuse "the SPRT lookup took over 15 s, stopped at branch $branch. $way_through"
  json="$(timeout -k 1 "$left" "$gh_bin" api "repos/$repo/actions/workflows/sprt.yml/runs?branch=$query&per_page=10" 2>/dev/null)" ||
    refuse "cannot look up the SPRT runs of branch $branch (gh missing, no network, an error or over 15 s), so a running SPRT cannot be ruled out. $way_through"
  runs="$(jq -r 'if (.workflow_runs | type) != "array" then error("no runs") else .workflow_runs[] | select(.status != "completed") | "\(.id) \(.head_sha)" end' <<<"$json" 2>/dev/null)" || runs=unreadable
  [[ -n $json ]] || runs=unreadable
  [[ $runs != unreadable ]] ||
    refuse "cannot read GitHub's answer on the SPRT runs of branch $branch. $way_through"
  while read -r id sha; do
    [[ -n $id ]] || continue
    if is_sprt "$dir" "$sha"; then
      refuse "an SPRT runs on branch $branch (run $id), and any push cancels the SPRT (CLAUDE.md, hard rules). Wait for it to end. A fix to the bot under test is the exception: put SPRT_RESTART=1 directly before git push in the command."
    fi
  done <<<"$runs"
}

# check_push DIR ARG...: the arguments after `git push`, run from DIR.
check_push() {
  local dir="$1" arg spec dest current="" all=0 tags=0 need_current=0 repo_given=0
  local -a positional=() branches=()
  shift
  while (($#)); do
    arg="$1"
    shift
    case $arg in
      --)
        positional+=("$@")
        break
        ;;
      --repo=*) repo_given=1 ;;
      --repo)
        repo_given=1
        (($#)) && shift
        ;;
      --push-option | --receive-pack | --exec) (($#)) && shift ;;
      --all | --mirror | --branches) all=1 ;;
      --tags) tags=1 ;;
      --*) ;;
      -*o) (($#)) && shift ;;
      -*) ;;
      *) positional+=("$arg") ;;
    esac
  done
  # The first positional argument is the remote, unless --repo names it.
  if ((!repo_given && ${#positional[@]} > 0)); then
    positional=("${positional[@]:1}")
  fi
  set -- ${positional[@]+"${positional[@]}"}
  if (($# == 0 && !tags && !all)); then
    need_current=1
  fi
  while (($#)); do
    spec="${1#+}"
    shift
    if [[ $spec == tag ]]; then
      (($#)) && shift
      continue
    fi
    if [[ $spec == *'$'* || $spec == *'`'* || $spec == *'{'* ]]; then
      need_current=1
      continue
    fi
    dest="${spec##*:}"
    if [[ $spec == : || $dest == *'*'* ]]; then
      all=1
      continue
    fi
    case $dest in
      HEAD | @) need_current=1 ;;
      '') ;;
      refs/heads/*) branches+=("${dest#refs/heads/}") ;;
      refs/*) ;;
      *) branches+=("$dest") ;;
    esac
  done
  if ((all)); then
    local list
    list="$(git -C "$dir" for-each-ref --format='%(refname:lstrip=2)' refs/heads 2>/dev/null)" ||
      refuse "cannot list the branches of $dir. $way_through"
    while IFS= read -r arg; do
      [[ -n $arg ]] && branches+=("$arg")
    done <<<"$list"
  fi
  if ((need_current)); then
    local rc=0
    current="$(git -C "$dir" symbolic-ref --quiet --short HEAD 2>/dev/null)" || rc=$?
    # Status 1: a detached HEAD, which names no branch.
    ((rc <= 1)) || refuse "cannot tell the current branch of $dir. $way_through"
    [[ -n $current ]] && branches+=("$current")
  fi
  for arg in ${branches[@]+"${branches[@]}"}; do
    check_branch "$dir" "$arg"
  done
}

# One command: its words are in `words`; `cwd` follows the cd commands.
check_command() {
  local level="$1" n=${#words[@]} k=0 i j dir name
  ((n > 0)) || return 0
  while ((k < n)); do
    case ${words[k]} in
      then | do | else | elif | if | while | until | '!' | '{' | '}' | time | env | sudo | command | exec | nohup | builtin) ;;
      timeout)
        while ((k + 1 < n)) && [[ ${words[k + 1]} == -* ]]; do k=$((k + 1)); done
        k=$((k + 1))
        ;;
      *) [[ ${words[k]} =~ ^[A-Za-z_][A-Za-z0-9_]*\+?= ]] || break ;;
    esac
    k=$((k + 1))
  done
  if ((k < n)); then
    name="${words[k]##*/}"
    case $name in
      cd | pushd)
        j=$((k + 1))
        while ((j < n)) && [[ ${words[j]} == -?* ]]; do j=$((j + 1)); done
        if ((j >= n)); then
          cwd="${HOME:-$cwd}"
        elif resolve_dir "$cwd" "${words[j]}" && [[ -d $resolved ]]; then
          cwd="$resolved"
        fi
        ;;
      bash | sh | zsh | dash)
        for ((j = k + 1; j < n - 1; j++)); do
          if [[ ${words[j]} =~ ^-[A-Za-z]*c[A-Za-z]*$ ]]; then
            check_script "${words[j + 1]}" $((level + 1))
            break
          fi
        done
        ;;
      eval) check_script "${words[*]:k+1}" $((level + 1)) ;;
    esac
  fi
  for ((i = 0; i < n; i++)); do
    [[ ${words[i]##*/} == git ]] || continue
    dir="$cwd"
    for ((j = i + 1; j < n; j++)); do
      case ${words[j]} in
        -C)
          j=$((j + 1))
          if ((j < n)) && resolve_dir "$dir" "${words[j]}"; then dir="$resolved"; fi
          ;;
        -c | --git-dir | --work-tree | --namespace | --config-env) j=$((j + 1)) ;;
        -*) ;;
        *) break ;;
      esac
    done
    if ((j >= n)) || [[ ${words[j]} != push ]]; then continue; fi
    if ((i > 0)) && [[ ${words[i - 1]} == SPRT_RESTART=1 ]]; then
      continue
    fi
    check_push "$dir" "${words[@]:j+1}"
  done
}

# check_script TEXT LEVEL: every command of a shell script.
check_script() {
  local text="$1" level="$2" line tokens
  local -a words=() stack=()
  ((level <= 4)) || return 0
  [[ $text == *git*push* ]] || return 0
  tokens="$(tokenize <<<"$text")" || refuse "the command cannot be parsed. $way_through"
  while IFS= read -r line; do
    case $line in
      W*) words+=("${line:1}") ;;
      *)
        check_command "$level"
        words=()
        if [[ $line == '(' ]]; then
          stack+=("$cwd")
        elif [[ $line == ')' ]] && ((${#stack[@]} > 0)); then
          cwd="${stack[-1]}"
          unset 'stack[-1]'
        fi
        ;;
    esac
  done <<<"$tokens"
}

cwd="$start_dir"
check_script "$cmd" 0
exit 0
