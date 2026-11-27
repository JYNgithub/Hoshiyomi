---
description: Implement a task in an isolated worktree and prepare a draft PR
subagent: true
---

Work on this task: $ARGUMENTS

Follow this workflow:

1. Read the repository's `AGENTS.md` and relevant project documentation.
2. Before editing, create a uniquely named worktree using OpenCode's worktree tool. Move this child session into the returned directory and wait until the move takes effect. Do not edit the original checkout.
3. In the worktree, verify the directory and working tree, then check the current branch with `git branch --show-current`. If it is empty (detached HEAD), create a unique task branch before editing, for example `agent/<task-slug>` (include an issue ID or unique suffix if needed) using `git switch -c <branch>`. Confirm the task branch is active; never make changes on the default branch or another task's branch.
4. Implement the task, add or update tests, run relevant project checks, and inspect the final diff. For Rust changes, follow `AGENTS.md`: run `cargo test -p hoshiyomi-dsp` and `cargo test -p hoshiyomi-plugin --no-default-features`. Do not claim checks passed if they failed or could not run; report environment-blocked builds clearly.
5. Commit the completed changes on this task's branch, push that branch, and open a **draft** PR with `gh` if the checks and credentials permit. If a check or publishing step is blocked, report that clearly; never claim a PR was created when it was not.
6. Never approve, merge, close, or mark a PR ready for review.

Report the worktree path, branch, changes, test results, draft PR URL (if created), and any blockers.
