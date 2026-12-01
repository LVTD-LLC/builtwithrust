use maud::{Markup, PreEscaped, html};

pub fn body(site_url: &str) -> Markup {
    let title = "uv lock --check vs uv sync: what each proves";
    let url = format!("{site_url}/guides/uv-lock-check-vs-sync");
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
          {"@type": "Article", "url": url, "headline": title,
           "datePublished":"2026-12-01", "dateModified":"2026-12-01",
           "author":{"@type":"Organization","name":"Built with Rust editorial","url":site_url}}
        ]
    });
    html! {
            article class="python-guide page" {
                nav class="small muted" aria-label="Breadcrumb" { a href="/" { "Projects" } " / " a href="/guides" { "Guides" } }
                h1 { (title) }
                p class="small muted" { "Built with Rust editorial · " time datetime="2026-12-01" { "December 1, 2026" } }
    p class="guide-lead" { "Use " code { "uv sync --locked" } " in CI when a dependency change without a matching lockfile should stop the build. Use " code { "uv lock --check" } " when you only need the lockfile verdict, not an installed environment. " code { "uv sync --frozen" } " answers a different question: can uv install the selection recorded in the existing lockfile? It can succeed even when a package newly required by the project is missing." }
    p { "Imagine a reviewer approving two changes: a Python import and a dependency line in pyproject.toml. The tests pass on the author's machine. Will a clean runner get the same package? There are three separate facts to establish: the declaration is reflected in the lock, the runner installs the appropriate selection, and the application can actually use it. A green check for any one of these is not evidence for the other two." }
    p { "The " a href="/projects/uv" { "uv project listing" } " introduces Astral's Rust-built Python package and project manager. If the problem is slow lint feedback rather than a missing dependency, the " a href="/guides/rust-python-tools" { "Python tools guide" } " distinguishes uv's job from Ruff's and Polars'. Here we'll evaluate just one reason to adopt uv: detecting a dependency handoff that looks complete but isn't." }
    h2 id="choose" { "Which command should own the check?" }
    p { "Think of the files as a shopping list, a receipt and a cupboard. The dependency list describes what you want; the lock records a resolution; the environment contains what Python can use. Reading the receipt doesn't count what's in the cupboard. Equally, filling the cupboard from yesterday's receipt doesn't tell you whether somebody changed today's list. Astral's " a href="https://docs.astral.sh/uv/concepts/projects/layout/" { "guide to project files" } " explains what belongs in version control: keep the project metadata and the lockfile, not the machine's virtual environment." }
    div class="task-table-wrap" tabindex="0" role="region" aria-label="uv command comparison" { table class="task-table" {
    thead { tr { th scope="col" { "What has to be true?" } th scope="col" { "Command" } th scope="col" { "Still unproven" } } }
    tbody {
    tr { th scope="row" { "The lock still satisfies the project" } td { code { "uv lock --check" } } td { "The runner has the packages installed." } }
    tr { th scope="row" { "Reject stale inputs; install the selected packages" } td { code { "uv sync --locked" } } td { "The application works with that selection." } }
    tr { th scope="row" { "Install from this lock without checking freshness" } td { code { "uv sync --frozen" } } td { "The lock includes the latest project edit." } }
    } } }
    p { "Freshness here is about agreement, not age. A newer release on an index does not by itself make a lock stale. Nor does every edit to a constraint require a different lock: the locked version might still satisfy the new range. The exercise below adds an entirely absent package rather than adjusting a range, so there is no ambiguity about whether the declaration changed the required package set. For the precise rules, see " a href="https://docs.astral.sh/uv/concepts/projects/sync/#checking-the-lockfile" { "Astral's lockfile checks" } "." }
    h2 id="fixture" { "Build an offline project with a visible result" }
    p { "This lab uses a fresh Bash session, uv and a local Python 3.11 or newer. We ran it on Linux with uv 0.13.9 and CPython 3.11.2. Run the blocks in order in the same shell. They create a disposable project and its own environment, disable downloads and use a new cache. Do not substitute your real project's environment: one step deliberately installs an extra package and another removes it. No index account, existing repository or downloaded test dependency is needed." }
    pre { code { r#"set -eu
uv_case=$(mktemp -d)
cd "$uv_case"
export UV_CACHE_DIR="$PWD/cache" UV_OFFLINE=1 UV_PYTHON_DOWNLOADS=never UV_NO_CONFIG=1 UV_PYTHON="$(command -v python3)" UV_PROJECT_ENVIRONMENT="$PWD/.venv"
unset VIRTUAL_ENV
uv --version
python3 --version
cat > pyproject.toml <<'TOML'
[project]
name = "receipt"
version = "0.1.0"
requires-python = ">=3.11"
dependencies = []
TOML
uv lock
cp uv.lock original.lock
uv lock --check
test ! -d .venv
uv sync --locked
.venv/bin/python -c 'from importlib.util import find_spec; assert find_spec("receipt_marker") is None'"# } }
    p { "There is no build backend and there are no dependencies yet. The initial lock is our control: the test command after the lock check verifies that no environment directory exists. A locked sync then creates one. The final assertion uses that environment's Python, not whichever Python happens to be on the shell path. A passing assertion prints nothing; an unexpected module or missing interpreter stops the exercise." }
    details { summary { "Create the single-file test wheel (run this block once)" }
    p { "This local package does nothing except expose a label. Building the wheel as a ZIP with Python's standard library keeps packaging tools and network access out of the experiment. Its distribution name is receipt-marker; its import name is receipt_marker. Keep the wheel in the project directory so that both the manual install and the later project declaration refer to the same file." }
    pre { code { r#"python3 - <<'WHEEL'
from zipfile import ZipFile
metadata = "receipt_marker-1.0.dist-info/"
files = {
    "receipt_marker.py": "LABEL = 'local wheel'\n",
    metadata + "METADATA": "Metadata-Version: 2.1\nName: receipt-marker\nVersion: 1.0\n",
    metadata + "WHEEL": "Wheel-Version: 1.0\nGenerator: fixture\nRoot-Is-Purelib: true\nTag: py3-none-any\n",
}
import base64, hashlib
rows = []
with ZipFile("receipt_marker-1.0-py3-none-any.whl", "w") as archive:
    for name, value in files.items():
        data = value.encode()
        archive.writestr(name, data)
        digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
        rows.append(f"{name},sha256={digest},{len(data)}")
    record = metadata + "RECORD"
    archive.writestr(record, "\n".join(rows + [record + ",,"]) + "\n")
WHEEL"# } }
    }
    h2 id="extra" { "Try a current lock with the wrong environment" }
    pre { code { r#"uv pip install --python .venv/bin/python ./receipt_marker-1.0-py3-none-any.whl
uv lock --check
.venv/bin/python -c 'import receipt_marker; print(receipt_marker.LABEL)'
uv sync --locked
.venv/bin/python -c 'from importlib.util import find_spec; assert find_spec("receipt_marker") is None'"# } }
    p { "The first import printed “local wheel” even though the lock check had just passed. That's not a failure of the lock checker. We asked it about the project declaration and lockfile, both of which still described an empty dependency list. We did not ask it to remove something a developer installed while debugging. An application importing that module could appear to work on this machine while failing in a clean checkout." }
    p { "The second command of interest is the locked sync. In this fixture, it uninstalled the wheel, and the final Python assertion confirmed the module was no longer discoverable. This is the default exact-sync behavior, not a special cleanup performed by the locked flag. The flag controls lock freshness; exactness controls what survives in the environment. If you ask for an inexact sync, don't use this result to promise cleanup. Astral documents the distinction under " a href="https://docs.astral.sh/uv/concepts/projects/sync/#handling-of-extraneous-packages" { "extraneous packages" } "." }
    h2 id="stale" { "Try uv sync --frozen against a stale lock" }
    p { "Now give the module a legitimate job. Declare it as a dependency in pyproject.toml, pointing uv to the local wheel, but leave the lock alone. The following two status lines are expected failures, so the block temporarily turns off the shell's exit-on-error behavior for those calls. Read the actual message, not just the number: you want a stale-lock refusal, not an interpreter or permissions error." }
    pre { code { r#"python3 - <<'PY'
from pathlib import Path
p = Path("pyproject.toml")
p.write_text(p.read_text().replace("dependencies = []", 'dependencies = ["receipt_marker"]'))
PY
cat >> pyproject.toml <<'TOML'
[tool.uv.sources]
receipt-marker = { path = "receipt_marker-1.0-py3-none-any.whl" }
TOML
set +e
uv lock --check; echo check-status=$?
uv sync --locked; echo locked-status=$?
set -e
uv sync --frozen
cmp uv.lock original.lock
.venv/bin/python -c 'from importlib.util import find_spec; assert find_spec("receipt_marker") is None'
echo "fixture $PWD""# } }
    p { "Our lock check exited 1, and the locked sync exited 1. Both reported that the lockfile needed to be updated. The frozen sync exited 0. The byte comparison succeeded, and Python still could not find the newly declared module. These are three observations about one checkout, not three contradictory definitions of success. Frozen installed the old selection; the other two refused to accept it as current. A failed sync is not a promise that the filesystem is untouched: for example, it may have already created an environment." }
    p { "To finish the change, regenerate the lock intentionally in the disposable project. Then repeat the same locked sync that failed before. The test is not a clean-looking diff or a successful resolver message; it's that the interpreter from this environment can now import the module and print its label. In a real repository, review the lock diff alongside the project edit rather than letting CI rewrite the input it was meant to check." }
    pre { code { r#"uv lock
uv sync --locked
.venv/bin/python -c 'import receipt_marker; print(receipt_marker.LABEL)'"# } }
    h2 id="handoff" { "Write down what a passing build means" }
    p { "For a pull request that only validates dependency metadata, the lock check is enough for that narrow purpose. Label the job accordingly. For a test job, run a locked sync for the intended dependency selection, then run the test under that environment. If the test depends on an optional extra, explicitly select it: keeping something in the lock is not the same as requesting its installation. Record the command that actually ran rather than calling the environment “fully synced.”" }
    p { "Frozen also has a legitimate use. In Astral's " a href="https://docs.astral.sh/uv/guides/integration/docker/#intermediate-layers-in-workspaces" { "Docker workspace example" } ", an intermediate layer does not yet have all the workspace member manifests. A frozen install can use the existing lock at that point. The later layer, with the full project available, performs the locked check. Dropping that later check would change what the build proves. Our local experiment tests flag behavior, not Docker layer caching or cross-platform installs." }
    p { "Copy these four fields into a build handoff. They let a reviewer distinguish a stale lock from an incomplete install without reconstructing the developer's shell history:" }
    ul {
    li { strong { "Inputs: " } "Which revision, Python version, uv version, extras and groups did the job use? A green test in a development environment is not evidence about a runtime image built with a different selection." }
    li { strong { "Lock verdict: " } "Which step would reject a pyproject.toml dependency change that the lock does not reflect? If a frozen install happens first, name the later step that has all the manifests." }
    li { strong { "Environment verdict: " } "Which command populates or cleans the environment? For this fixture the evidence is one missing import after removal and one successful import after the dependency becomes legitimate." }
    li { strong { "Application verdict: " } "Which test actually exercises the feature that needs the dependency? Importing a marker is enough for this lab, not for checking the behavior of your production application." }
    }
    p { "If the team can't name the failing step when somebody forgets to update the lock, repeat the stale-lock case before adopting the pipeline. If the lock check already works but local and CI results still differ, compare the selected groups and the Python executable before changing flags. For other tools used alongside uv, browse the " a href="/categories/developer-tools" { "developer tools directory" } "." }

                script type="application/ld+json" { (PreEscaped(schema.to_string())) }
            }
        }
}
