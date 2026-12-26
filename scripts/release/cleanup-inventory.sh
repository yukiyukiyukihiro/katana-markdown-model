#!/usr/bin/env bash

ensure_clean() {
  local status
  status="$(git status --porcelain)"
  if [[ -n "$status" ]]; then
    echo "Refusing cleanup with dirty working tree." >&2
    exit 1
  fi
}

check_remote_default() {
  local target status
  if target="$(git symbolic-ref -q "refs/remotes/$REMOTE_NAME/HEAD")"; then
    if [[ "$target" != "refs/remotes/$REMOTE_NAME/$DEFAULT_BRANCH" ]]; then
      echo "Remote default $target does not match $DEFAULT_BRANCH." >&2
      exit 1
    fi
  else
    status=$?
    if (( status != 1 )); then exit "$status"; fi
  fi
}

merged_into() {
  local status
  if git merge-base --is-ancestor "$1" "$2"; then
    return 0
  else
    status=$?
    if (( status != 1 )); then exit "$status"; fi
    return 1
  fi
}

collect_worktrees() {
  local current entry path="" ref dirty
  current="$(git rev-parse --show-toplevel)"
  inventory="$(mktemp)"
  trap 'rm -f "$inventory"' EXIT
  git worktree list --porcelain -z > "$inventory"
  while IFS= read -r -d '' entry; do
    case "$entry" in
      worktree\ *) path="${entry#worktree }" ;;
      branch\ refs/heads/release/*)
        ref="${entry#branch }"
        if [[ "$path" != "$current" ]] && merged_into "$ref" "refs/heads/$DEFAULT_BRANCH"; then
          dirty="$(git -C "$path" status --porcelain)"
          if [[ -n "$dirty" ]]; then
            echo "Refusing cleanup with changes in $path." >&2
            exit 1
          fi
          delete_worktrees+=("$path")
        fi
        ;;
    esac
  done < "$inventory"
}

collect_branches() {
  local refs ref branch status
  refs="$(git for-each-ref --format='%(refname)' 'refs/heads/release/' "refs/remotes/$REMOTE_NAME/release/")"
  while IFS= read -r ref; do
    case "$ref" in
      refs/heads/release/*)
        branch="${ref#refs/heads/}"
        if [[ "$branch" == "$current_ref" || "$branch" == "$DEFAULT_BRANCH" ]]; then continue; fi
        if merged_into "$ref" "refs/heads/$DEFAULT_BRANCH"; then
          delete_local_branches+=("$branch")
        fi
        ;;
      refs/remotes/*)
        if (( local_only == 1 )); then continue; fi
        branch="${ref#refs/remotes/$REMOTE_NAME/}"
        if [[ "$branch" == "$DEFAULT_BRANCH" ]]; then continue; fi
        if ! merged_into "$ref" "refs/remotes/$REMOTE_NAME/$DEFAULT_BRANCH"; then continue; fi
        if git show-ref --verify --quiet "refs/heads/$branch"; then
          continue
        else
          status=$?
          if (( status != 1 )); then exit "$status"; fi
        fi
        delete_remote_branches+=("$branch")
        ;;
    esac
  done <<< "$refs"
}
