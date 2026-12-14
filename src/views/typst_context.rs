//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const REPO: &str = "https://github.com/typst/typst/tree/v0.15.1";
const CRATES: &str = "https://github.com/typst/typst/tree/v0.15.1/crates";
const RELEASE: &str = "https://github.com/typst/typst/releases/tag/v0.15.1";
const OPEN_SOURCE: &str = "https://typst.app/open-source/";
const PRICING: &str = "https://typst.app/pricing/";
const WORLD: &str = "https://docs.rs/typst/0.15.1/typst/trait.World.html";
const INPUTS: &str = "https://typst.app/docs/reference/foundations/sys/";
const PLUGINS: &str = "https://typst.app/docs/reference/foundations/plugin/";

const CLI: &str = "typst compile --input customer=\"Ferris GmbH\" --input total=\"€1,240.00\" invoice.typ";
const SOURCE: &str = "#set page(width: 120mm, height: auto, margin: 12mm)\n= Invoice for #sys.inputs.customer\nTotal due: *#sys.inputs.total* \\\nIssued #datetime.today().display()";
const DEPS: &str = "cargo add typst@=0.15.1 typst-layout@=0.15.1 typst-pdf@=0.15.1\ncargo add typst-kit@=0.15.1 --no-default-features --features embedded-fonts";
// The exact file we compiled and ran on December 14, 2026; kept separate so the page shows it byte for byte.
const EXAMPLE: &str = include_str!("examples/typst_invoice.rs.txt");

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="typst"
            data-ph-capture-attribute-bwr-surface="typst_rust"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose typst-context" aria-labelledby="typst-rust" {
            h2 id="typst-rust" { "Is Typst written in Rust?" }
            p {
                "The open-source part is. The " (outbound(REPO, "repository_visit", "typst/typst repository")) " holds the compiler and the "
                code { "typst" } " command-line tool, split into " a href=(CRATES) { "17 Rust crates" } " at v0.15.1: parsing, evaluation, layout, and PDF, SVG, PNG and HTML export. "
                "GitHub counts about 85% of its code as Rust; most of the rest is Typst documents used as tests. "
                "Incremental recompilation comes from the " code { "comemo" } " crate, PDF writing from " code { "krilla" } ", and "
                a href=(PLUGINS) { "plugins" } " are WebAssembly modules run by the " code { "wasmi" } " interpreter. It is licensed Apache-2.0."
            }
            p {
                "The editor at typst.app is a separate product. Typst " a href=(OPEN_SOURCE) { "calls the web app closed-source" } " and says it uses the compiler under the hood."
            }
            h3 { "Can you self-host Typst?" }
            ul {
                li {
                    strong { "The compiler, yes. " }
                    "It is one binary you can run on a laptop or a server; the " (outbound(RELEASE, "release_visit", "v0.15.1 release")) " has builds for Linux, macOS and Windows. "
                    "It has no editor or graphical interface."
                }
                li {
                    strong { "The web app, only on a paid plan. " }
                    "Running typst.app's editor in your own data center is the " a href=(PRICING) { "On-Premises plan" } ", with custom pricing and a five-member minimum. There is no open-source version of the editor."
                }
            }

            h2 id="typst-generate" { "Generate a PDF from Rust with Typst" }
            p {
                "Both routes below produced the same one-page invoice from this template. Values come in through "
                a href=(INPUTS) { code { "sys.inputs" } } ", so the template never has to be rewritten per customer:"
            }
            pre { code { (SOURCE) } }
            h3 { "From the command line" }
            pre { code { (CLI) } }
            p { "If a value is missing, the compiler stops with an error that points to the line using it: " code { "dictionary does not contain key \"customer\"" } ". It does not print an empty field." }
            h3 { "Inside your program, with the typst crate" }
            p {
                "To compile without a separate process, add the crates and implement the " a href=(WORLD) { code { "World" } } " trait. "
                "That trait is everything the compiler can see: the source, files, fonts and today's date."
            }
            pre { code { (DEPS) } }
            pre { code { (EXAMPLE) } }
            h3 { "What we saw with typst 0.15.1" }
            ol {
                li {
                    strong { "No fonts, no error. " }
                    "With the " code { "store.extend(fonts::embedded())" } " line removed, the program still exited normally and wrote a valid one-page PDF with no text on it, and Typst reported no warnings. "
                    "The " code { "embedded-fonts" } " feature bundles four families: Libertinus Serif, New Computer Modern, New Computer Modern Math and DejaVu Sans Mono. If your template names another family, add that font to the store as well."
                }
                li {
                    strong { "Your " code { "World" } " decides which files Typst can read. " }
                    "Adding " code { "#image(\"logo.png\")" } " to the template failed with " code { "failed to load file (access denied)" } ", because " code { "file()" } " above refuses everything. "
                    "To allow images or data files, read them from a folder you choose in that method."
                }
                li {
                    strong { "Add " code { "typst-layout" } " yourself. " }
                    code { "typst::compile" } " needs to know which document type to build. The paged one, " code { "PagedDocument" } ", is not re-exported by the " code { "typst" } " crate in 0.15.1; importing it from there failed to compile."
                }
                li {
                    strong { "You choose the date. " }
                    "The command-line tool uses the system clock for " code { "datetime.today()" } " unless you pass " code { "--creation-timestamp" } " or set " code { "SOURCE_DATE_EPOCH" } ". The example returns a fixed date, so rebuilding the same invoice gives the same text."
                }
            }
            p {
                "More " a href="/categories/productivity" { "productivity tools built with Rust" } ", or " a href="/?stack=wasm" { "other projects that use WebAssembly" } "."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-14" { "December 14, 2026" }
                " on Linux with the official typst 0.15.1 x86_64 binary (its checksum matched the release) and the 0.15.1 crates built with Rust 1.99.1. "
                "Both routes wrote a one-page PDF; we extracted its text and looked at a rendered page. Crate and language details come from the v0.15.1 source and GitHub on the same day. "
                "We did not test Windows or macOS, typst.app or the On-Premises plan."
            }
        }
    }
}
