# 0018: Control git from the changes panel

- Status: Accepted
- Date: 2026-12-27

## Context

The user reviews changes in the app, but had to leave it to stage, commit, push or switch branches. The changes panel should do all of this, as in VS Code.

## Decision

**The checkbox still means "I have read this".** Staging has its own groups and its own buttons, so ADR 0014 stays true: reviewing never changes git.

**Every action runs the `git` command**, as in ADR 0005. Hooks, signing and the settings of the user apply. The app never asks for a password: git must already know how to sign in. One action runs at a time.

**Committing with nothing staged commits everything**, including new files. The button then says "Commit All".

**Discarding does not delete.** The files move to `onlycode/discarded` inside the git folder, then git restores its version. This is why no dialog asks for confirmation, and why a discard can be undone, unless a file changed in the meantime.

**Staging one change writes the index directly.** A patch would be refused when a nearby change is already staged. The lines are placed in the staged version of the file, which is then stored with `git hash-object`.

**The panel shows the whole repository**, even when the open folder is only a part of it, because a commit takes everything that is staged.

## Consequences

- A diff still compares the last commit with the file on disk, for staged files too.
- Discarded files stay in the git folder until the user removes them.
- A pull that needs a merge or a rebase follows the git settings. Without a setting, git refuses and the user picks "Pull with Rebase".
- A long push or pull cannot be stopped from the app.
