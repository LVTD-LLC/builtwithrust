use maud::{Markup, PreEscaped, html};

// Lab commands live outside html! so formatting cannot alter the published shell text.
const NAIVE_COPY: &str = r#"mkdir naive && cp data/db.sqlite3 naive/
ls -l data
sqlite3 -readonly naive/db.sqlite3 'SELECT count(*) FROM users; SELECT count(*) FROM ciphers; PRAGMA integrity_check;'"#;

const BACKUP: &str = r#"bk="$lab/backup"; mkdir "$bk"
sqlite3 data/db.sqlite3 ".backup '$bk/db.sqlite3'"
for f in attachments sends config.json rsa_key.pem rsa_key.der rsa_key.pub.der; do
  [ -e "data/$f" ] && cp -a "data/$f" "$bk/"
done
find "$bk" -type f"#;

const BUILT_IN: &str = r#"DATA_FOLDER="$lab/data" vaultwarden backup
# Backup to '/tmp/vwlab-uFampc/data/db_20261215_120800.sqlite3' was successful

cd /tmp && vaultwarden backup; echo "exit=$?"
# Backup failed. DieselCon. ... "unable to open database file"
# exit=1"#;

const STOPPED: &str = r#"kill -TERM "$(cat data.pid)"   # our lab kept the server PID here; wait for it to exit
ls data | grep sqlite3
mkdir stopped-db-only stopped-pair
cp data/db.sqlite3 stopped-db-only/
cp data/db.sqlite3 data/db.sqlite3-wal stopped-pair/
sqlite3 -readonly stopped-db-only/db.sqlite3 'SELECT count(*) FROM ciphers;'
sqlite3 -readonly stopped-pair/db.sqlite3 'SELECT count(*) FROM ciphers;'"#;

const CHECK: &str = r#"#!/bin/sh
# usage: check-restore.sh <restored-data-folder>; run before starting Vaultwarden on it
d=$1; fail=0
if [ -s "$d/db.sqlite3-wal" ]; then
  echo "STOP: non-empty db.sqlite3-wal."
  echo "  Copied together with this db.sqlite3? Fold it in: sqlite3 $d/db.sqlite3 'PRAGMA wal_checkpoint(TRUNCATE);'"
  echo "  Left over from an older database? Delete it and db.sqlite3-shm. Then run this check again."
  exit 1
fi
check=$(sqlite3 -readonly "$d/db.sqlite3" 'PRAGMA integrity_check;' | head -n 1)
echo "integrity_check: $check"
[ "$check" = ok ] || fail=1
sqlite3 -readonly "$d/db.sqlite3" "SELECT 'users ' || count(*) FROM users;
  SELECT 'items ' || count(*) FROM ciphers;
  SELECT 'attachment rows ' || count(*) FROM attachments;"
sqlite3 -readonly "$d/db.sqlite3" "SELECT cipher_uuid || '/' || id, file_size FROM attachments;" |
while IFS='|' read -r path size; do
  if [ ! -f "$d/attachments/$path" ]; then echo "MISSING attachments/$path"
  elif [ "$(wc -c < "$d/attachments/$path")" -ne "$size" ]; then echo "SIZE MISMATCH attachments/$path"
  fi
done > "$d.attachment-problems"
cat "$d.attachment-problems"
[ -s "$d.attachment-problems" ] && fail=1
rm -f "$d.attachment-problems"
[ -f "$d/rsa_key.pem" ] || echo "WARN: no rsa_key.pem; existing sessions and invitation links will stop working"
[ "$fail" -eq 0 ] && echo "RESULT: pass" || echo "RESULT: fail"
exit "$fail""#;

const DRILLS: &str = r#"mkdir r-db && cp "$bk/db.sqlite3" r-db/
check-restore.sh "$lab/r-db"
# integrity_check: ok
# users 1
# items 3
# attachment rows 1
# MISSING attachments/392d3a13-87b2-46c0-bf1b-be632c01176b/b61b7792addaabf15a5f
# WARN: no rsa_key.pem; existing sessions and invitation links will stop working
# RESULT: fail

mkdir r-full && cp -a "$bk"/. r-full/
check-restore.sh "$lab/r-full"
# integrity_check: ok
# users 1
# items 3
# attachment rows 1
# RESULT: pass"#;

const START_DRILL: &str = r#"DATA_FOLDER="$lab/r-full" ROCKET_ADDRESS=127.0.0.1 ROCKET_PORT=18080 \
  WEB_VAULT_ENABLED=false DOMAIN=http://127.0.0.1:18080 LOG_LEVEL=warn vaultwarden"#;

const PAIRED: &str = r#"mkdir p2 && cp data/db.sqlite3 data/db.sqlite3-wal p2/
cp -a data/attachments data/rsa_key.pem p2/
check-restore.sh "$lab/p2"          # stops: non-empty WAL
sqlite3 p2/db.sqlite3 'PRAGMA wal_checkpoint(TRUNCATE);'
check-restore.sh "$lab/p2"          # items 5, RESULT: pass"#;

const STALE: &str = r#"cp -a data stale-a && cp "$bk/db.sqlite3" stale-a/db.sqlite3
sqlite3 stale-a/db.sqlite3 'SELECT count(*) FROM ciphers; PRAGMA integrity_check;'
# 5
# ok"#;

pub fn body(site_url: &str) -> Markup {
    let title = "Vaultwarden backup and restore: what to copy";
    let url = format!("{site_url}/guides/vaultwarden-backup-restore");
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
          {"@type": "Article", "url": url, "headline": title,
           "datePublished":"2026-12-15", "dateModified":"2026-12-15",
           "about": {"@type": "SoftwareApplication", "name": "Vaultwarden", "applicationCategory": "SecurityApplication", "softwareVersion": "1.37.5", "url": format!("{site_url}/projects/vaultwarden")},
           "author":{"@type":"Organization","name":"Built with Rust editorial","url":site_url}}
        ]
    });
    html! {
            article class="python-guide page" {
                nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
                h1 { (title) }
                p class="small muted" { "Built with Rust editorial · " time datetime="2026-12-15" { "December 15, 2026" } }
    p class="guide-lead" { "A Vaultwarden backup with the default SQLite database needs three things: a consistent copy of " code { "db.sqlite3" } ", the " code { "attachments" } " folder and " code { "rsa_key.pem" } ". Make the database copy with SQLite’s " code { ".backup" } " or " code { "vaultwarden backup" } ", not " code { "cp" } ". In our test with Vaultwarden 1.37.5, a plain copy of " code { "db.sqlite3" } " contained no users and no items, because no checkpoint had yet moved them out of the write-ahead log. A real instance may instead lose only its newest changes. It also passed SQLite’s integrity check. Before you trust a backup, restore it into a scratch folder and check that every attachment row has its file." }
    p { "The " a href="/projects/vaultwarden" { "Vaultwarden listing" } " introduces the Rust server that works with Bitwarden clients. This guide is for self-hosters who already run it with SQLite and want to know what a restore actually needs. We ran every backup and restore below against a disposable instance and recorded what the server returned afterwards." }
    h2 id="answer" { "What each piece did in our restore test" }
    p { "The official " a href="https://github.com/dani-garcia/vaultwarden/wiki/Backing-up-your-vault" { "Backing up your vault" } " wiki page lists what lives in the data folder and which parts need a backup. The table adds what we saw when each piece was missing or handled the wrong way." }
    div class="task-table-wrap" tabindex="0" role="region" aria-label="Vaultwarden backup pieces and restore results" { table class="task-table" {
    thead { tr { th scope="col" { "Piece" } th scope="col" { "Wiki status" } th scope="col" { "What our test showed" } } }
    tbody {
    tr { th scope="row" { code { "db.sqlite3" } " via " code { "cp" } } td { "Required, but copy safely" } td { "Copied while the server ran: 0 users, 0 items, integrity check " code { "ok" } ". Copied after the process exited on SIGTERM: 0 of 5 items." } }
    tr { th scope="row" { code { "db.sqlite3" } " via " code { ".backup" } } td { "Recommended method" } td { "All 3 items, the user and the attachment row." } }
    tr { th scope="row" { code { "attachments/" } } td { "Required" } td { "Left out: the item still listed its attachment, but the download returned 404." } }
    tr { th scope="row" { code { "rsa_key.pem" } } td { "Recommended" } td { "Left out: the server made a new key silently. The old access token got 401 and the refresh token " code { "invalid_grant" } "; a fresh login worked." } }
    tr { th scope="row" { "Old " code { "db.sqlite3-wal" } } td { "Delete before restoring a " code { ".backup" } " copy" } td { "Left in place, it was replayed onto the restored file: 5 items instead of the backup’s 3, or a malformed database." } }
    } } }
    p { "Two other parts are listed on the wiki and were not exercised here: " code { "sends" } " (optional; Send files) and " code { "config.json" } " (recommended if you use the admin page; it can hold the admin token and SMTP credentials in plain text). The " code { "icon_cache" } " folder is optional. The wiki’s folder tree also shows " code { "rsa_key.der" } " and " code { "rsa_key.pub.der" } "; a fresh 1.37.5 data folder in our run contained only " code { "rsa_key.pem" } ", so copy whichever " code { "rsa_key*" } " files exist." }
    h2 id="wal" { "Why copying db.sqlite3 is not enough" }
    p { "Vaultwarden turns on SQLite’s write-ahead log by default. New writes go to " code { "db.sqlite3-wal" } " first and reach the main file later, at a checkpoint. The " a href="https://www.sqlite.org/wal.html" { "SQLite WAL documentation" } " says the WAL is part of the database’s persistent state and should be kept with the database when it is copied or moved." }
    p { "In our lab, the running server had one account, three items and one 300,000-byte attachment. The data folder held a 278,528-byte " code { "db.sqlite3" } " and a 111,272-byte " code { "db.sqlite3-wal" } "." }
    pre { code { (NAIVE_COPY) } }
    p { "The copy printed " code { "0" } ", " code { "0" } " and " code { "ok" } ". The file was a valid SQLite database. It simply did not contain the data yet. A backup job that checks only that the file opens would have passed." }
    p { "Stopping the server first was not enough either. We added two more items, sent SIGTERM and waited for the process to exit." }
    pre { code { (STOPPED) } }
    p { "The WAL was still there after the process exited. The database file alone returned " code { "0" } " items; the database with its WAL returned " code { "5" } ". SQLite normally deletes the WAL when the last connection closes cleanly, and its documentation notes the file can be left behind when a process exits without doing so. In a separate SIGINT trial the WAL also remained, and the database file alone was missing the newest item. Copying the whole data folder while the server is stopped keeps the pair together. Copying only " code { "db.sqlite3" } " does not." }
    h2 id="backup" { "Make a consistent backup while the server runs" }
    p { "SQLite’s " a href="https://www.sqlite.org/howtocorrupt.html#_backup_or_restore_while_a_transaction_is_active" { "corruption guide" } " lists the safe ways to copy a database that is in use, including the backup API behind the " code { "sqlite3" } " " code { ".backup" } " command and " code { "VACUUM INTO" } ". We used the backup API through the " code { "sqlite3" } " command, then copied the other files the wiki lists, skipping those that did not exist. The " code { "ls -l" } " and " code { "find" } " output quoted in this guide is trimmed to sizes and paths." }
    pre { code { (BACKUP) } }
    p { "The backup held " code { "db.sqlite3" } ", " code { "rsa_key.pem" } " and one file under " code { "attachments" } ". A query on the backup returned 3 items. That query also left an empty " code { "db.sqlite3-wal" } " and a 32,768-byte " code { "db.sqlite3-shm" } " in the backup folder, which were copied into the full restore below. They did no harm there, but query a copy of the backup, or delete those two files, so the backup folder holds only what you meant to keep." }
    p { "The order matters a little. The database snapshot is taken first, then the attachment files are copied. A file added between the two steps is harmless. A file deleted between them would leave a row without its file. The restore check below catches that case." }
    h3 id="built-in" { "The built-in backup command" }
    p { "Since 1.32.1 the server binary has its own command. In the " a href="https://github.com/dani-garcia/vaultwarden/blob/1.37.5/src/db/mod.rs" { "1.37.5 source" } " it opens the configured SQLite file read-only and runs " code { "VACUUM INTO" } "." }
    pre { code { (BUILT_IN) } }
    p { "Three details matter. The backup file is written next to the live database file, which is the data folder by default, so it is not an off-site copy until you move it. It covers only the database: no attachments, Send files or RSA key. And it reads the same configuration as the server, so run it with the same " code { "DATA_FOLDER" } " or " code { "DATABASE_URL" } ". Run from another directory without them, it failed with exit status 1. The wiki’s Docker form, " code { "docker exec -it vaultwarden /vaultwarden backup" } ", runs inside the container’s own environment. We did not test it in Docker." }
    p { "The wiki also suggests " a href="/projects/rustic" { "rustic" } " or restic for keeping copies elsewhere, especially when attachments are large. Point the backup tool at the folder you just made, not at the live data folder. The " a href="/guides/rustic-backup-restore" { "rustic restore exercise" } " shows how to check that files come back intact." }
    h2 id="check" { "Check a restore before you start the server" }
    p { "Restore into a new folder, never over the live one, and inspect it before Vaultwarden opens it. This script needs only " code { "sh" } " and the " code { "sqlite3" } " command-line tool; the official Docker image does not include " code { "sqlite3" } ", so run it on the host. It checks for a leftover WAL, runs " code { "PRAGMA integrity_check" } ", prints counts and compares each attachment row with a file of the recorded size." }
    pre { code { (CHECK) } }
    p { "Opening a backup with " code { "sqlite3" } " can create an empty " code { "-wal" } " file next to it. The script only fails on a non-empty one. We ran it on two restores: one with only the database, one with the full backup folder." }
    pre { code { (DRILLS) } }
    p { "The item and attachment counts were identical in both. Only the per-file check separated the incomplete restore from the complete one. A restore test that counts items in the client would have passed the incomplete restore too." }
    h2 id="start" { "What the server did with each restore" }
    p { "We then started the server on each folder and replayed requests from before the restore." }
    pre { code { (START_DRILL) } }
    ul {
    li { strong { "Database only: " } "Vaultwarden started with no log warning about the missing key (at " code { "LOG_LEVEL=warn" } ") and created a new " code { "rsa_key.pem" } ". The old access token returned 401 and the old refresh token " code { "invalid_grant" } ". After a new login, sync returned 3 items and 1 attachment. Downloading that attachment returned 404." }
    li { strong { "Full backup: " } "The old access token still worked, the refresh succeeded and the downloaded attachment had the same SHA-256 as the original upload." }
    }
    p { "This matches the wiki. Without the RSA key, every user has to log in again and open email invitations stop working. Nothing breaks loudly, so a restore can look fine on the first login. For a drill on a copy of a real instance, bind it to " code { "127.0.0.1" } " on a spare port as above, and do not give it your production mail settings. A restored " code { "config.json" } " can carry SMTP settings from the admin page, so review it before starting a drill." }
    h2 id="stale-wal" { "Do not leave the old WAL behind" }
    p { "The wiki says to delete an existing " code { "db.sqlite3-wal" } " before restoring a database made with " code { ".backup" } " or " code { "VACUUM INTO" } ". We tested what happens if you do not. We copied the stopped server’s data folder, which still had its 160,712-byte WAL, and replaced only " code { "db.sqlite3" } " with the 3-item backup." }
    pre { code { (STALE) } }
    p { "SQLite applied the old WAL to the restored file and reported 5 items. The rollback silently did not happen, and the integrity check passed. With the built-in backup file instead (" code { "VACUUM INTO" } ", shared-memory file removed), three of three trials reported " code { "database disk image is malformed" } " and index errors, while a count of items still returned 3. Vaultwarden still started on that folder and served all 3 items and the attachment, so the damage was invisible from a client. SQLite’s " a href="https://www.sqlite.org/howtocorrupt.html#_mispairing_database_files_and_hot_journals_" { "list of mispairing mistakes" } " includes overwriting a database without deleting its journal." }
    p { "Deleting the WAL and shared-memory files before the restore fixed both cases: 3 items, integrity " code { "ok" } "." }
    p { "A WAL is only wrong when it belongs to a different database. If you backed up by stopping the server and copying " code { "db.sqlite3" } " with its own WAL, keep them together. The check script stops on any non-empty WAL because it cannot tell the two cases apart; for a matched pair, fold the WAL into the database first." }
    pre { code { (PAIRED) } }
    p { "The checkpoint moved the WAL into the database and removed it. The check then reported all 5 items. Never run that checkpoint on a leftover WAL: that is exactly the replay that undid the restore above." }
    h2 id="checklist" { "A restore drill you can repeat" }
    ol {
    li { strong { "Back up the database safely: " } "use " code { "sqlite3 … \".backup …\"" } " or " code { "vaultwarden backup" } " with the server’s own configuration, or stop the server and copy the database and its WAL together." }
    li { strong { "Copy the files next to it: " } code { "attachments" } ", " code { "rsa_key*" } ", and " code { "sends" } " and " code { "config.json" } " if you use them. Move the built-in backup file off the data folder’s disk." }
    li { strong { "Restore into a scratch folder: " } "never over the live data. Bring no leftover " code { "-wal" } " or " code { "-shm" } " files from the old folder; a WAL copied as a pair with its own database belongs there, folded in as shown above." }
    li { strong { "Run the check: " } "expect " code { "RESULT: pass" } ", no MISSING lines and the item count you expect." }
    li { strong { "Start a throwaway instance: " } "localhost only, no production mail settings. Log in with a client and open one attachment." }
    li { strong { "Delete the drill copy: " } "it contains your vault database, encrypted data and possibly your admin token." }
    }
    p { "For other self-hosted services written in Rust, the " a href="/categories/security" { "Security category" } " lists Vaultwarden next to Kanidm and other tools. The same rule applies to any of them that store data in SQLite: copy the database with its WAL, or use SQLite’s backup methods." }
    h2 id="method" { "Method and limits" }
    p { "We ran this lab on December 15, 2026, on x86_64 Linux in a container. The server was the " code { "vaultwarden" } " binary from the official " code { "vaultwarden/server:1.37.5-alpine" } " amd64 image, the latest " a href="https://github.com/dani-garcia/vaultwarden/releases/tag/1.37.5" { "Vaultwarden release" } " at the time, run directly with its default SQLite database. The " code { "sqlite3" } " tool was the official 3.55.0 Linux build, checked against the SHA3-256 published by sqlite.org. We created data through the server’s HTTP API with placeholder encrypted strings, not with an official Bitwarden client. The server stores what clients send already encrypted, so this exercises files and database rows. It does not test client unlock, organizations, Send files, PostgreSQL, MySQL, Docker volumes or filesystem snapshots. Item IDs and file names in the output belong to our disposable instance." }
    p class="small muted" { "Sources and lab checked " time datetime="2026-12-15" { "December 15, 2026" } ": Vaultwarden 1.37.5 release, source and Backing up your vault wiki page; SQLite WAL and How To Corrupt documentation." }

                script type="application/ld+json" { (PreEscaped(schema.to_string())) }
            }
        }
}
