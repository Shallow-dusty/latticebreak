#!/usr/bin/env bash
set -euo pipefail

# Project-local helper for the Devin dual-branch verification protocol:
#   - review/<slug>    : code-only snapshot pushed to origin (Shallow-dusty/*)
#   - artifacts/<slug> : --orphan branch created by Devin for SUMMARY.md, logs/, screenshots/
#
# Never mixes review artifacts into code branches.

usage() {
  cat <<'EOF'
Usage:
  scripts/devin-handoff.sh push <worktree> <slug>
  scripts/devin-handoff.sh diff <worktree> <slug> [base-ref]
  scripts/devin-handoff.sh pull-artifacts <worktree> <slug> <dest-dir>
  scripts/devin-handoff.sh cleanup <worktree> <slug>
EOF
  exit 2
}

require_owner_origin() {
  local wt="$1"
  local url
  url="$(git -C "$wt" remote get-url origin 2>/dev/null || true)"
  if [[ "$url" != *"Shallow-dusty/"* ]]; then
    echo "error: origin remote ($url) does not belong to Shallow-dusty/; refusing to proceed" >&2
    exit 1
  fi
}

validate_slug() {
  local slug="$1"
  if [[ -z "$slug" || "$slug" == *".."* || "$slug" == *" "* || "$slug" == /* ]]; then
    echo "error: invalid slug: $slug" >&2
    exit 1
  fi
}

cmd="${1:-}"
[[ -n "$cmd" ]] || usage
shift

case "$cmd" in
push)
  [[ $# -eq 2 ]] || usage
  wt="$1"; slug="$2"
  validate_slug "$slug"
  require_owner_origin "$wt"
  sha="$(git -C "$wt" rev-parse HEAD)"
  git -C "$wt" push origin "HEAD:refs/heads/review/$slug"
  remote_sha="$(git -C "$wt" ls-remote origin "refs/heads/review/$slug" | awk '{print $1}')"
  if [[ "$remote_sha" != "$sha" ]]; then
    echo "error: remote SHA mismatch ($remote_sha != $sha)" >&2
    exit 1
  fi
  echo "OK pushed review/$slug -> $remote_sha"
  echo "Expected Devin orphan branch: artifacts/$slug"
  ;;
diff)
  [[ $# -eq 2 || $# -eq 3 ]] || usage
  wt="$1"; slug="$2"; base="${3:-HEAD}"
  validate_slug "$slug"
  require_owner_origin "$wt"
  git -C "$wt" fetch origin "refs/heads/review/$slug:refs/remotes/origin/review/$slug"
  git -C "$wt" log --oneline "$base..origin/review/$slug"
  git -C "$wt" diff --stat "$base..origin/review/$slug"
  ;;
pull-artifacts)
  [[ $# -eq 3 ]] || usage
  wt="$1"; slug="$2"; dest="$3"
  validate_slug "$slug"
  require_owner_origin "$wt"
  git -C "$wt" fetch origin "refs/heads/artifacts/$slug:refs/remotes/origin/artifacts/$slug"
  mkdir -p "$dest"
  git -C "$wt" archive "refs/remotes/origin/artifacts/$slug" | tar -x -C "$dest"
  echo "OK extracted artifacts/$slug -> $dest"
  ;;
cleanup)
  [[ $# -eq 2 ]] || usage
  wt="$1"; slug="$2"
  validate_slug "$slug"
  require_owner_origin "$wt"
  git -C "$wt" push origin --delete "review/$slug" || true
  git -C "$wt" push origin --delete "artifacts/$slug" || true
  echo "OK cleaned review/$slug and artifacts/$slug"
  ;;
*)
  usage
  ;;
esac
