use maud::{Markup, PreEscaped, html};

// Lab commands live outside html! so formatting cannot alter the published shell text.
const FIXTURE: &str = r#"set -eu
lab=$(mktemp -d)
cd "$lab"
fclones --version
mkdir -p data/library/2024 data/downloads data/.backup data/inbox
cd data
yes beach-photo | head -c 200000 > library/2024/beach.jpg
yes meeting-notes | head -c 50000 > library/2024/notes.pdf
ln library/2024/beach.jpg library/beach-link.jpg
cp library/2024/beach.jpg downloads/beach.jpg
cp library/2024/beach.jpg 'downloads/beach (1).jpg'
cp library/2024/beach.jpg .backup/beach.jpg
cp library/2024/notes.pdf downloads/notes.pdf
cp library/2024/beach.jpg inbox/beach-edited.jpg
printf X | dd of=inbox/beach-edited.jpg bs=1 seek=199999 conv=notrunc status=none
sha256sum library/2024/beach.jpg library/2024/notes.pdf > ../library.sha256"#;

const SCOPE: &str = r#"fclones group . > ../default.txt
fclones group . --hidden > ../report.txt
grep -c '^    /' ../default.txt ../report.txt
cat ../report.txt"#;

const DEFAULT_DRY_RUN: &str = r#"fclones remove --dry-run < ../report.txt"#;

const KEEP_PATH: &str = r#"fclones remove --dry-run --keep-path 'library/**' < ../report.txt 2>/dev/null | grep -c /library/ || true
fclones remove --dry-run --keep-path '**/library/**' < ../report.txt 2>/dev/null | grep -c /library/ || true"#;

const STALE_REPORT: &str = r#"cp -a . ../stale && cd ../stale
fclones group . --hidden > ../stale.txt
sleep 2
printf Z | dd of=downloads/beach.jpg bs=1 seek=10 conv=notrunc status=none
fclones remove --dry-run --keep-path '**/library/**' < ../stale.txt; echo "status=$?"
cd ../data"#;

const HARD_LINKS: &str = r#"cp -a . ../links && cd ../links
stat -c '%i %h %n' library/2024/beach.jpg library/beach-link.jpg
fclones group . --hidden > ../links.txt
before=$(du -sb --apparent-size . | cut -f1)
fclones remove --keep-path '**/downloads/beach.jpg' --keep-path '**/downloads/notes.pdf' < ../links.txt
after=$(du -sb --apparent-size . | cut -f1)
echo "freed=$((before - after))"
cd ../data"#;

const QUARANTINE: &str = r#"fclones move ../quarantine --keep-path '**/library/**' < ../report.txt
sha256sum -c ../library.sha256
find . -type f | sort
find ../quarantine -type f | sort"#;

pub fn body(site_url: &str) -> Markup {
    let title = "fclones: control which duplicate survives";
    let url = format!("{site_url}/guides/fclones-duplicate-cleanup");
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
          {"@type": "Article", "url": url, "headline": title,
           "datePublished":"2026-12-08", "dateModified":"2026-12-08",
           "about": {"@type": "SoftwareApplication", "name": "fclones", "applicationCategory": "UtilitiesApplication", "url": format!("{site_url}/projects/fclones")},
           "author":{"@type":"Organization","name":"Built with Rust editorial","url":site_url}}
        ]
    });
    html! {
            article class="python-guide page" {
                nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
                h1 { (title) }
                p class="small muted" { "Built with Rust editorial · " time datetime="2026-12-08" { "December 8, 2026" } }
    p class="guide-lead" { "By default, " code { "fclones remove" } " keeps the first path in each group of its report and removes the rest. That first path is not necessarily the copy you care about: in our test it was a hidden backup folder for one group and a Downloads copy for the other, so the dry run planned to delete every path in the photo library, including a second hard-linked name for the photo. Before removing anything, protect the originals with a " code { "--keep-path" } " pattern that matches the full path, such as " code { "'**/library/**'" } ". Move the redundant copies into a quarantine folder instead of deleting them, and measure the freed space yourself." }
    p { "The " a href="/projects/fclones" { "fclones listing" } " introduces the Rust command-line duplicate finder. This guide answers one question: which copy will actually be left once the cleanup command runs? The answer depends on scan scope, report order, path patterns, hard links and what changed after the scan. Each of these can be checked on a fixture before you point the tool at real files." }
    h2 id="answer" { "Which copy stays?" }
    p { "fclones separates finding from changing. " code { "fclones group" } " writes a report; " code { "remove" } ", " code { "move" } " and " code { "link" } " read that report from standard input. The " a href="https://github.com/pkolaczk/fclones/blob/v0.35.0/fclones/README.md#removing-files" { "fclones README" } " states that by default it keeps the files given at the beginning of each list and acts on the files at the end. The table summarizes what each control did in our run." }
    div class="task-table-wrap" tabindex="0" role="region" aria-label="fclones cleanup controls" { table class="task-table" {
    thead { tr { th scope="col" { "Question" } th scope="col" { "Control" } th scope="col" { "What our run showed" } } }
    tbody {
    tr { th scope="row" { "Which folders were scanned?" } td { code { "--hidden" } ", " code { "--no-ignore" } } td { "Without " code { "--hidden" } ", the copy in " code { ".backup" } " was missing from the report. A " code { ".gitignore" } " listing " code { "downloads/" } " excluded that folder even though the directory was not a Git repository." } }
    tr { th scope="row" { "Which copy survives by default?" } td { "Report order" } td { "The first path listed. Here: " code { ".backup/beach.jpg" } " and " code { "downloads/notes.pdf" } "." } }
    tr { th scope="row" { "How do I protect originals?" } td { code { "--keep-path '**/library/**'" } } td { "Kept every library path. A relative " code { "'library/**'" } " protected nothing and printed no warning." } }
    tr { th scope="row" { "Can I undo the cleanup?" } td { code { "fclones move <dir>" } } td { "Only if you use " code { "move" } "; fclones has no restore command. Moved files sat in the quarantine folder below their original absolute paths." } }
    tr { th scope="row" { "How much space did I get back?" } td { code { "du" } } td { "The removal message reported 850.0 KB; the tree shrank by 650,000 bytes, because two names pointed to one hard-linked file." } }
    tr { th scope="row" { "What if files changed after the scan?" } td { "Fresh report" } td { "A newer modification time made fclones skip that group, yet the exit status was 0. A same-length edit with the old timestamp restored went unnoticed." } }
    } } }
    h2 id="fixture" { "Build a disposable duplicate set" }
    p { "This lab needs Linux, Bash, GNU coreutils and fclones on your " code { "PATH" } ". We ran it on December 8, 2026, with the official " a href="https://github.com/pkolaczk/fclones/releases/tag/v0.35.0" { "fclones 0.35.0 Linux musl release" } ", the latest GitHub release at that time, on x86_64 in a container overlay filesystem. Run the blocks in order in the same shell. Everything is created under a new temporary directory; do not substitute a real folder." }
    p { "The fixture models a common mess. A photo library holds the originals, plus a second name for one photo created with a hard link. Downloads holds two copies of the photo and one of the notes. A hidden backup folder holds another copy. An inbox holds an edited photo that has the same size but a different last byte, so it must not be grouped with the others. The checksum file records the two library originals so that you can confirm they are unchanged at the end." }
    pre { code { (FIXTURE) } }
    p { "Reports, copies and the quarantine folder live beside " code { "data" } ", not inside it, so later scans never treat a report as a candidate file." }
    h2 id="scope" { "Check the scan scope first" }
    pre { code { (SCOPE) } }
    p { "The default report listed 6 paths; the " code { "--hidden" } " report listed 7. The extra one was " code { ".backup/beach.jpg" } ". The README documents that hidden files and files matched by " code { ".gitignore" } " or " code { ".fdignore" } " are skipped unless you add " code { "--hidden" } " and " code { "--no-ignore" } ". In a separate run we added a " code { ".gitignore" } " containing " code { "downloads/" } " to the fixture, which was not a Git repository. The default scan then found no groups at all; " code { "--no-ignore --hidden" } " restored all seven paths. The " a href="/guides/ripgrep-hidden-ignored-files" { "ripgrep guide to hidden and ignored files" } " walks through the same family of filters for text search." }
    p { "The edited inbox photo never appeared: identical size, different content. The hard-linked library name did appear, inside the photo group of five paths. Two hard links on their own do not form a group, as the " a href="https://github.com/pkolaczk/fclones/blob/v0.35.0/fclones/README.md#handling-links" { "link handling notes" } " explain. Inside a group of real copies, though, each name is listed and counted as redundant, which inflates the totals shown later." }
    h2 id="default" { "Preview the default cleanup" }
    pre { code { (DEFAULT_DRY_RUN) } }
    p { "The dry run printed five " code { "rm" } " commands: both Downloads photos, both library names for the photo, and the library notes. It would have kept " code { ".backup/beach.jpg" } " and " code { "downloads/notes.pdf" } ". This is documented behavior: fclones followed the report order. The risk is assuming that the report order matches what you consider the original." }
    p { "That order did not follow a simple alphabetical rule either: " code { "library/beach-link.jpg" } " was listed before " code { "library/2024/beach.jpg" } ". Issue " a href="https://github.com/pkolaczk/fclones/issues/354" { "#354" } ", still open when we checked, reports that the order of the folders given to " code { "group" } " does not control removal ranking. Use explicit rules instead of relying on position. " code { "--priority" } " ranks by list position, timestamps or nesting depth; " code { "--keep-path" } " and " code { "--keep-name" } " exempt matching files; " code { "--path" } " and " code { "--name" } " restrict which files may be dropped." }
    h2 id="keep-path" { "Protect the originals with a full-path pattern" }
    pre { code { (KEEP_PATH) } }
    p { "The first command printed 3: three library paths were still scheduled for removal. The second printed 0. The report stores absolute paths, and in this version a keep pattern is checked against the whole path. " code { "library/**" } " and " code { "./library/**" } " both protected nothing in our run, without a warning in the dry-run output. A pattern that begins with " code { "**/" } " or with the absolute directory worked. Issue " a href="https://github.com/pkolaczk/fclones/issues/231" { "#231" } " shows a related mistake: its reporter passed a bare directory where a pattern such as " code { "/path/**" } " was required, then closed the issue as a misreading rather than a bug." }
    p { "Make the dry run prove the protection rather than trusting the flag. Count the protected paths in the planned commands, and expect zero. If you protect several roots, repeat the option once per pattern." }
    h2 id="stale" { "Rescan if files may have changed" }
    p { "A report is a snapshot. The next block copies the fixture, scans the copy, waits, edits one byte in a Downloads photo, then previews the cleanup with the old report." }
    pre { code { (STALE_REPORT) } }
    p { "fclones warned that the file had been updated after the report timestamp and declined to plan anything for the photo group. It still planned to remove the unrelated Downloads notes, and the command ended with " code { "status=0" } ". A script that checks only the exit status would not see the skipped group, so read the warnings or keep the log." }
    p { "The " a href="https://github.com/pkolaczk/fclones/blob/v0.35.0/fclones/src/dedupe.rs" { "0.35.0 cleanup code" } " compares each file's length with the group and rejects a group if a modification time is later than the report. It does not hash the content again. In one more trial we edited the hidden backup copy, the one the default order would keep, and then restored its old modification time with " code { "touch -r" } ". The default dry run accepted the stale report and planned to delete every other copy, including the library originals. Ordinary edits update the timestamp, but tools that preserve timestamps can produce this state. Generate the report immediately before cleanup, and keep the original you trust protected by path." }
    h2 id="hard-links" { "Measure the space instead of reading the message" }
    pre { code { (HARD_LINKS) } }
    p { "The two library names shared one inode with a link count of 2. This copy keeps the Downloads files and really removes the rest. fclones reported " code { "Processed 5 files and reclaimed 850.0 KB space" } "; the directory total fell by 650,000 bytes. The difference is exactly one 200,000-byte photo: the library file was counted once per name. GNU " a href="https://www.gnu.org/software/coreutils/manual/html_node/du-invocation.html" { "du counts only one of several hard links" } " to the same file, so it gives the better estimate of data actually released. Measure with the same tool before and after, on the same paths." }
    p { "If hard links themselves are a duplicate-storage strategy for you, " code { "fclones link" } " replaces redundant copies with links rather than deleting them, and " code { "fclones dedupe" } " uses filesystem copy-on-write support where available. The README lists the platform limits. Neither was tested here." }
    h2 id="quarantine" { "Move duplicates to a quarantine folder" }
    pre { code { (QUARANTINE) } }
    p { "Both library checksums printed " code { "OK" } ". The data folder kept the library originals, the hard-linked name and the edited inbox photo. The quarantine received four files: the hidden backup, both Downloads photos and the Downloads notes. Each was placed below its complete original path, so " code { "downloads/beach.jpg" } " appeared under " code { "../quarantine" } " followed by the absolute path of the lab. That makes it clear where a file came from and avoids name collisions, but the nesting can be deep." }
    p { "fclones reported " code { "reclaimed 650.0 KB" } " for the move. The bytes are still on disk until you delete the quarantine. Inspect the remaining tree, open the files you care about, and delete the quarantine only after that review. If you also need an independent backup before cleanup, the " a href="/guides/rustic-backup-restore" { "Rustic restore exercise" } " shows how to check that a restored file matches the original." }
    h2 id="checklist" { "Before you clean real files" }
    p { "Before a real run, check these five things. Each maps to a step that failed or surprised us in the fixture." }
    ol {
    li { strong { "Scope: " } "Write down the roots and whether hidden and ignored files are included. Compare the default and " code { "--hidden --no-ignore" } " path counts when a folder seems to be missing." }
    li { strong { "Survivor rule: " } "Name the folder whose copies must remain, and express it as a full-path " code { "--keep-path" } " pattern. Do not rely on report order." }
    li { strong { "Dry-run proof: " } "Count the planned commands that touch protected paths. The expected count is zero." }
    li { strong { "Fresh report: " } "Regenerate the report immediately before " code { "remove" } " or " code { "move" } "; in our test a two-second gap was enough to make it stale. Read the warnings; a skipped group does not change the exit status." }
    li { strong { "Reversible step: " } "Use " code { "move" } " into a quarantine, verify the remaining tree, then delete the quarantine. Check reclaimed space with " code { "du" } " on the same paths, not the fclones summary." }
    }
    p { "To work out where the space went before looking for duplicates, the " a href="/categories/productivity#disk-usage-workflows" { "disk usage section of the productivity directory" } " compares " a href="/projects/dust" { "Dust" } " and " a href="/projects/dua-cli" { "dua" } " on the same hard-link and apparent-size questions. Scope of this guide: one Linux container, one fclones version, small synthetic files. It is not a speed comparison and does not cover macOS, Windows, network shares, " code { "--cache" } " or the fclones desktop app." }
    p class="small muted" { "Sources and lab checked " time datetime="2026-12-08" { "December 8, 2026" } ": fclones 0.35.0 release and README, 0.35.0 source, GitHub issues #231 and #354, and the GNU coreutils du manual." }

                script type="application/ld+json" { (PreEscaped(schema.to_string())) }
            }
        }
}
