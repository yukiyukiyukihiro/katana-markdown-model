#!/usr/bin/env bash
set -euo pipefail

DEFAULT_BRANCH="${KATANA_DEFAULT_BRANCH:-master}"
REMOTE_NAME="${KATANA_REMOTE:-origin}"
TARGET_VERSION="${KATANA_RELEASE_VERSION:-}"
apply_changes=0
skip_pull=0
local_only=0

usage() {
  cat <<'EOF'
Usage: scripts/release/cleanup-after-release.sh [options]

Options:
  --default-branch <name>   Branch name to switch to before cleanup (default: master).
  --remote <name>           Git remote to inspect and clean (default: origin).
  --version <vX.Y.Z>        Verify the GitHub Release exists before cleanup.
  --apply                   Execute deletion (omit for dry-run).
  --skip-pull               Skip pull --ff-only (for offline/manual testing).
  --local-only              Leave remote branches untouched.
  --help                    Show this help.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --default-branch)
      DEFAULT_BRANCH="$2"
      shift 2
      ;;
    --remote)
      REMOTE_NAME="$2"
      shift 2
      ;;
    --version)
      TARGET_VERSION="$2"
      shift 2
      ;;
    --apply)
      apply_changes=1
      shift
      ;;
    --skip-pull)
      skip_pull=1
      shift
      ;;
    --local-only)
      local_only=1
      shift
      ;;
    --help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage
      exit 1
      ;;
  esac
done

require_release() {
  if [[ -z "${TARGET_VERSION}" ]]; then
    return 0
  fi
  if ! command -v gh >/dev/null 2>&1; then
    echo "gh is required to verify release existence when --version is set." >&2
    exit 1
  fi
  if ! gh release view "${TARGET_VERSION}" --repo "${GITHUB_REPOSITORY:-yukiyukiyukihiro/katana-markdown-model}" >/dev/null 2>&1; then
    echo "Release ${TARGET_VERSION} could not be verified; aborting cleanup." >&2
    exit 1
  fi
}

script_dir="$(cd "$(dirname "$0")" && pwd)"
source "$script_dir/cleanup-inventory.sh"

current_ref="$(git symbolic-ref --short HEAD)"
require_release
ensure_clean
git switch "$DEFAULT_BRANCH"
if (( skip_pull == 0 )); then
  git pull --ff-only "$REMOTE_NAME" "$DEFAULT_BRANCH"
fi
ensure_clean
check_remote_default

delete_local_branches=()
delete_remote_branches=()
delete_worktrees=()
collect_worktrees
collect_branches
if (( ${#delete_remote_branches[@]} == 0 )); then
  echo "No remote release branches to clean."
else
  for branch_name in "${delete_remote_branches[@]}"; do
    if (( apply_changes == 1 )); then
      git push "${REMOTE_NAME}" --delete "${branch_name}"
      echo "Deleted remote branch: ${REMOTE_NAME}/${branch_name}"
    else
      echo "[dry-run] would delete remote branch: ${REMOTE_NAME}/${branch_name}"
    fi
  done
fi

for path in "${delete_worktrees[@]}"; do
  if (( apply_changes == 1 )); then
    git worktree remove "$path"
    echo "Deleted worktree: $path"
  else
    echo "[dry-run] would delete worktree: $path"
  fi
done

if (( ${#delete_local_branches[@]} == 0 )); then
  echo "No local release branches to clean."
else
  for branch in "${delete_local_branches[@]}"; do
    if (( apply_changes == 1 )); then
      git branch -d "$branch"
      echo "Deleted local branch: ${branch}"
    else
      echo "[dry-run] would delete local branch: ${branch}"
    fi
  done
fi

if (( apply_changes == 1 )); then
  git worktree prune
  echo "Pruned stale worktrees."
fi

echo "Release cleanup completed for ${DEFAULT_BRANCH}."
