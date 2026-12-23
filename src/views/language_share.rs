//! "Is it written in Rust?" answered from the listing's own repository, using
//! the language statistics GitHub publishes (synced by `github.rs`).

use crate::db::Project;
use maud::{Markup, html};

/// These listings answer the question in more depth in their own section.
const ANSWERED_ELSEWHERE: &[&str] = &["tauri", "typst", "zed"];

/// The day this section first shipped: a content change for sitemap `lastmod`.
pub const PUBLISHED: &str = "2026-12-22T00:00:00Z";

/// Rust's share in percent, when GitHub reports enough Rust to say something.
/// Release-only and mirror repositories hold no Rust and say nothing about the app.
fn rust_share(shares: &[(String, f64)]) -> Option<f64> {
    shares.iter().find(|(name, share)| name == "Rust" && *share >= 1.0).map(|(_, share)| *share)
}

pub fn has_answer(p: &Project) -> bool {
    !ANSWERED_ELSEWHERE.contains(&p.slug.as_str()) && rust_share(&p.language_shares()).is_some()
}

/// `97.2%`, `100%`, and never a rounded-up 100% for a repository that has other code.
pub fn percent(share: f64) -> String {
    if share >= 100.0 {
        return "100%".into();
    }
    let tenths = (share * 10.0).round().min(999.0) / 10.0;
    if tenths.fract() == 0.0 { format!("{tenths:.0}%") } else { format!("{tenths:.1}%") }
}

/// ` The next largest are Shell (2.7%), Nix (1.2%) and C (0.6%).`
fn next_largest(others: &[String]) -> String {
    match others {
        [] => String::new(),
        [only] => format!(" The next largest is {only}."),
        [rest @ .., last] => format!(" The next largest are {} and {last}.", rest.join(", ")),
    }
}

/// The same share as a number, for lists that compare several projects.
pub fn repository_share(p: &Project) -> Option<f64> {
    rust_share(&p.language_shares())
}

/// Sidebar value.
pub fn rust_percent(p: &Project) -> Option<String> {
    rust_share(&p.language_shares()).map(percent)
}

pub fn section(p: &Project) -> Markup {
    let shares = p.language_shares();
    let (Some(rust), true, Some(repo)) = (rust_share(&shares), has_answer(p), p.repo_url.as_deref()) else {
        return html! {};
    };
    let name = crate::github::repo_path(repo);
    // The next three languages, ignoring traces.
    let others: Vec<String> = shares
        .iter()
        .filter(|(name, share)| name != "Rust" && *share >= 0.5)
        .take(3)
        .map(|(name, share)| format!("{name} ({})", percent(*share)))
        .collect();
    let (largest, largest_share) = &shares[0];
    html! {
        section class="language-share" aria-labelledby="written-in-rust" {
            h2 id="written-in-rust" {
                @if rust >= 50.0 { "Is " (p.name) " written in Rust?" } @else { "How much of the " (p.name) " repository is Rust?" }
            }
            svg class="rust-meter" viewBox="0 0 100 1" preserveAspectRatio="none" aria-hidden="true" {
                rect width=(rust) height="1" fill="currentColor" {}
            }
            p {
                @if rust >= 90.0 { "Yes. " } @else if rust >= 50.0 { "Mostly. " }
                "Rust is " strong { (percent(rust)) } " of the code in the "
                a href=(repo) rel="noopener nofollow" target="_blank"
                    data-ph-capture-attribute-bwr-action="repository_visit"
                    data-ph-capture-attribute-bwr-project=(p.slug)
                    data-ph-capture-attribute-bwr-surface="project_language_share"
                    data-ph-capture-attribute-bwr-schema="1" { (name.as_deref().unwrap_or("GitHub")) }
                " repository"
                @if rust < 50.0 && largest != "Rust" { ", where " (largest) " is the largest language at " (percent(*largest_share)) }
                "."
                @if !others.is_empty() && (rust >= 50.0 || largest == "Rust") {
                    (next_largest(&others))
                }
                @if rust < 50.0 {
                    " The count covers the whole repository, which can include tests, a frontend or other projects, so it is not a measure of " (p.name) " alone."
                }
            }
            details {
                summary {
                    "How GitHub counts code"
                    @if let (Some(at), Some(date)) = (&p.github_synced_at, p.github_synced_date()) {
                        span { "Updated " time datetime=(at) { (date) } }
                    }
                }
                p { "GitHub counts bytes of code, excluding files it identifies as vendored, generated or documentation." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn percentages_stay_honest_at_the_edges() {
        for (share, expected) in [(100.0, "100%"), (99.97, "99.9%"), (97.24, "97.2%"), (45.0, "45%"), (1.04, "1%")] {
            assert_eq!(percent(share), expected);
        }
    }
}
