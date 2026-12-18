//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const RELEASE: &str = "https://github.com/jj-vcs/jj/releases/tag/v0.48.0";
const REPO: &str = "https://github.com/jj-vcs/jj/tree/v0.48.0";
const INSTALL_DOCS: &str = "https://docs.jj-vcs.dev/latest/install-and-setup/";
const CRATE: &str = "https://crates.io/crates/jj-cli";

const INSTALL: &str = "cargo install --locked --bin jj jj-cli   # needs Rust 1.97.1 or newer
brew install jj                           # macOS / Linux with Homebrew
winget install jj-vcs.jj                  # Windows
pacman -S jujutsu                         # Arch Linux";
const IDENTITY: &str = "jj config set --user user.name \"Ferris Crab\"
jj config set --user user.email ferris@example.com";
const NO_IDENTITY: &str = "$ jj git push --bookmark try
Error: Won't push commit 129596ddb6dd since it has no author and/or committer set";
const INIT: &str = "$ cd app            # an existing Git clone
$ jj git init
Done importing changes from the underlying Git repo.
Setting the revset alias `trunk()` to `main@origin`.
Hint: The following remote bookmarks aren't associated with the existing local bookmarks:
  main@origin
Hint: Run the following command to keep local bookmarks updated on future pulls:
  jj bookmark track main@origin
Initialized repo in \".\"
$ jj bookmark track main@origin
Started tracking 1 remote bookmarks.";
const DAILY: &str = "$ jj st                              # no git add: edits are already in the working-copy commit
Working copy changes:
M main.rs
A notes.txt
Working copy  (@) : svyqwzlt 791d3dc0 (no description set)
Parent commit (@-): mkltpuws 9b6a2ab8 main | Initial commit
$ jj commit -m \"Print a greeting\"     # describe it and start a new empty change on top
$ jj bookmark create greet -r @-      # a bookmark is what Git calls a branch
$ jj git push --bookmark greet
Changes to push to origin:
  bookmark: greet [add to c978a5aae454]";
const STALE_BOOKMARK: &str = "$ jj commit -m \"Expand notes\"
$ jj git push
Warning: No bookmarks/tags found in revsets.git-push: remote_bookmarks(remote=exact:remote)..@ (remote=origin)
Nothing changed.
$ jj bookmark move greet --to @-
Moved 1 bookmarks to qmlskxtt 55e78f6d greet* | Expand notes
$ jj git push
Changes to push to origin:
  bookmark: greet [move forward from c978a5aae454 to 55e78f6dd399]";
const CONFLICT: &str = "$ jj git fetch
$ jj rebase -b greet -o main
Rebased 3 commits to destination.
Warning: There are unresolved conflicts at these paths:
main.rs    2-sided conflict
$ jj git push --bookmark greet
Error: Won't push commit 5f5d73d56e02 since it has conflicts
$ jj new greet-          # a new change on top of the first conflicted commit
$ $EDITOR main.rs        # fix the conflict markers
$ jj squash              # move the fix into that commit
Existing conflicts were resolved or abandoned from 2 commits.
$ jj git push --bookmark greet
Changes to push to origin:
  bookmark: greet [move sideways from 55e78f6dd399 to 6be64341b071]";
const UNDO_PUSH: &str = "$ jj git push --change @-
Creating bookmark push-svyqwzltnqns for revision svyqwzltnqns
$ jj undo
Warning: Undoing a push operation often leads to conflicted bookmarks.
$ git --git-dir=../remote.git branch
  greet
* main
  push-svyqwzltnqns          # still on the remote";
const DELETE_PUSHED: &str = "jj bookmark delete push-svyqwzltnqns
jj git push --deleted";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="jujutsu"
            data-ph-capture-attribute-bwr-surface="jujutsu_git"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose jujutsu-context" aria-labelledby="jj-git" {
            h2 id="jj-git" { "Jujutsu (jj) on a Git repository" }
            p {
                "Jujutsu is a version control system written in Rust. Its command is " code { "jj" } ". "
                "It stores your history in an ordinary Git repository, so you can use it on a project you already have and keep pushing to GitHub or any Git server. "
                "Your teammates can keep using Git and never notice."
            }
            p { "What changes when you switch from Git to jj:" }
            ul {
                li {
                    strong { "There is no staging area. " }
                    "Your working copy is itself a commit, shown as " code { "@" } ". Each " code { "jj" } " command saves your edits into it first, so there is no " code { "git add" } "."
                }
                li {
                    strong { "Branches are called bookmarks, and they stay where you put them. " }
                    "Making a new commit does not move a bookmark forward. You move it yourself before you push."
                }
                li {
                    strong { "A conflict does not stop you. " }
                    "A rebase with conflicts finishes, and the conflict is saved inside the commits. You fix it when it suits you."
                }
                li {
                    strong { "Everything can be undone. " }
                    code { "jj op log" } " lists every operation, and " code { "jj undo" } " reverses the last one."
                }
            }
            ul {
                li { "Current version: " (outbound(RELEASE, "release_visit", "0.48.0")) ", released December 3, 2026. License: Apache-2.0. Source: " (outbound(REPO, "repository_visit", "jj-vcs/jj")) "." }
                li {
                    "jj reads and writes Git data itself (through " code { "gix" } ", the Rust Git library), but it runs your installed "
                    code { "git" } " program to fetch and push. With no " code { "git" } " on the PATH, " code { "jj log" } " still worked and "
                    code { "jj git fetch" } " and " code { "jj git push" } " failed with " code { "Could not execute the git process" } "."
                }
            }

            h3 id="jj-install" { "Install jj and set your name" }
            p {
                "On crates.io the package is " (outbound(CRATE, "package_visit", "jj-cli")) " and the binary is " code { "jj" } ". "
                "The " (outbound(INSTALL_DOCS, "docs_visit", "official install guide")) " lists these, among others. We tested the release binary and the " code { "cargo install" } " line:"
            }
            pre { code { (INSTALL) } }
            p {
                "Then set your name and email for jj. It does not read " code { "user.name" } " and " code { "user.email" } " from your Git config, "
                "even when Git has them set:"
            }
            pre { code { (IDENTITY) } }
            p {
                "If you skip this, jj still lets you make commits, with an empty author, and only warns. You find out when you push:"
            }
            pre { code { (NO_IDENTITY) } }
            p {
                "Setting your name afterwards only applies to new commits. To fix one you already made, run "
                code { "jj metaedit --update-author -r <commit>" } "."
            }

            h3 id="jj-start" { "Start using jj in an existing Git clone" }
            p {
                "Run " code { "jj git init" } " inside the clone. In 0.48.0 this puts a " code { ".jj" } " folder next to " code { ".git" } " and leaves your files alone, "
                "so " code { "git" } " commands keep working in the same folder. Read the hint it prints:"
            }
            pre { code { (INIT) } }
            p {
                "Without " code { "jj bookmark track main@origin" } ", " code { "jj git fetch" } " updates " code { "main@origin" } " but leaves your local "
                code { "main" } " where it was, so you end up working on an old " code { "main" } ". "
                "If you clone with " code { "jj git clone" } " instead, jj tracks " code { "main" } " for you."
            }
            p { "A normal change, from edit to push:" }
            pre { code { (DAILY) } }
            p {
                "After " code { "jj commit" } " or " code { "jj new" } ", " code { "git status" } " in the same folder says "
                code { "Not currently on any branch" } ". That is expected: jj points Git's HEAD at the parent of your working-copy commit (" code { "@-" } "), not at a branch."
            }

            h3 id="jj-gotchas" { "Where Git habits trip you up" }
            p {
                strong { "Your bookmark doesn't follow new commits. " }
                "We committed a second change and ran " code { "jj git push" } ". It pushed nothing and still exited with status 0, because " code { "greet" } " was still on the first commit:"
            }
            pre { code { (STALE_BOOKMARK) } }
            p {
                "To skip naming bookmarks entirely, " code { "jj git push --change @-" } " creates one named after the change (such as "
                code { "push-svyqwzltnqns" } ") and pushes it."
            }
            p {
                strong { "A rebase can succeed with conflicts. " }
                "A teammate changed the same line on " code { "main" } ". The rebase finished, and jj refused to push until the conflict was fixed:"
            }
            pre { code { (CONFLICT) } }
            p {
                "The " code { "-" } " in " code { "greet-" } " means the parent of " code { "greet" } ". Here that was the first conflicted commit; "
                "jj prints the exact one to use in its hint. Fixing it there also fixed the commit above it."
            }
            p {
                strong { "jj undo doesn't unpush. " }
                "Undoing a push restores your local state only. The branch stays on the remote:"
            }
            pre { code { (UNDO_PUSH) } }
            p {
                "jj suggests running " code { "jj redo" } " right away. To remove the branch from the remote, delete the bookmark and push the deletion:"
            }
            pre { code { (DELETE_PUSHED) } }
            p {
                strong { "Someone else pushed to your branch. " }
                "If the bookmark moved on the remote since you last fetched, " code { "jj git push" } " refuses with "
                code { "unexpectedly moved on the remote" } ". After " code { "jj git fetch" } ", " code { "jj bookmark list" } " shows the bookmark as "
                code { "(conflicted)" } ", with both commits. Pick the one you want with "
                code { "jj bookmark set <name> -r <commit>" } " and push again."
            }
            p {
                "Prefer a terminal interface for plain Git? See " a href="/projects/gitui" { "GitUI" } " and the "
                a href="/categories/developer-tools#git-workflows" { "Git workflows section of the developer tools directory" } ". "
                "For reading diffs, see " a href="/projects/difftastic" { "difftastic" } " and " a href="/projects/delta" { "delta" } "."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-18" { "December 18, 2026" }
                " with the jj 0.48.0 Linux x86_64 (musl) release binary, whose SHA-256 matched the digest GitHub lists, and Git 2.47.3, "
                "pushing to a local bare repository rather than GitHub. Command output is trimmed; commit IDs will differ on your machine. "
                "We did not test macOS, Windows, SSH remotes or GitHub authentication."
            }
        }
    }
}
