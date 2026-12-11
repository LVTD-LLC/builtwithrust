//! Job board: a cached list and one cached page per job.
use crate::db::Job;
use maud::{Markup, html};

fn salary(j: &Job) -> Option<String> {
    let prefix = match j.salary_currency.as_str() {
        "USD" => "$".into(),
        "EUR" => "€".into(),
        "GBP" => "£".into(),
        other => format!("{other} "),
    };
    let amount =
        |n: i64| if n >= 1000 && n % 1000 == 0 { format!("{prefix}{}k", n / 1000) } else { format!("{prefix}{n}") };
    let range = match (j.salary_min, j.salary_max) {
        (Some(a), Some(b)) if a != b => format!("{} – {}", amount(a), amount(b)),
        (Some(a), Some(_)) => amount(a),
        (Some(a), None) => format!("From {}", amount(a)),
        (None, Some(b)) => format!("Up to {}", amount(b)),
        (None, None) => return None,
    };
    let period = match j.salary_period.as_str() {
        "hour" => "hr",
        "month" => "mo",
        _ => "yr",
    };
    Some(format!("{range}/{period}"))
}

fn workplace_label(w: &str) -> &'static str {
    match w {
        "hybrid" => "Hybrid",
        "onsite" => "On-site",
        _ => "Remote",
    }
}

pub fn date(iso: &str) -> &str {
    iso.split('T').next().unwrap_or(iso)
}

fn meta(j: &Job) -> Markup {
    html! {
        ul class="stats" {
            li { span { "Company" } span class="leader" {} span class="value" { (j.company) } }
            @if let Some(l) = j.location.as_deref().filter(|l| !l.is_empty()) {
                li { span { "Location" } span class="leader" {} span class="value" { (workplace_label(&j.workplace)) " · " (l) } }
            } @else {
                li { span { "Workplace" } span class="leader" {} span class="value" { (workplace_label(&j.workplace)) } }
            }
            @if let Some(s) = j.seniority.as_deref().filter(|s| !s.is_empty()) {
                li { span { "Level" } span class="leader" {} span class="value" { (s) } }
            }
            @if let Some(s) = salary(j) {
                li { span { "Salary" } span class="leader" {} span class="value" { (s) } }
            }
        }
    }
}

fn logo(j: &Job) -> Markup {
    html! { @if let Some(url)=&j.logo_url { img src=(url) alt="" width="44" height="44" loading="lazy" class="job-logo"; } }
}

pub fn index(jobs: &[Job], base: &str) -> Markup {
    let mut rows: Vec<&Job> = jobs.iter().filter(|j| j.published != 0).collect();
    rows.sort_by_key(|j| (std::cmp::Reverse(j.featured), std::cmp::Reverse(j.posted_at.clone())));
    html! {
        section class="page" {
            (schema(serde_json::json!({"@context":"https://schema.org","@type":"CollectionPage","name":"Rust jobs","url":format!("{base}/jobs"),"mainEntity":{"@type":"ItemList","itemListElement":rows.iter().enumerate().map(|(i,j)|serde_json::json!({"@type":"ListItem","position":i+1,"url":format!("{base}/jobs/{}",j.slug)})).collect::<Vec<_>>()}})))
            h1 { "Rust jobs" }
            p class="lede" { "Companies hiring Rust engineers. Each opening links to the employer's own posting." }
            @if rows.is_empty() {
                p class="empty" { "No open roles right now. Check back soon." }
            } @else {
                div class="grid" {
                    @for j in rows {
                        a class={ "card job-row" @if j.featured != 0 { " card-featured" } } href={ "/jobs/" (j.slug) } {
                            div class="card-head" {
                                (logo(j)) h3 { (j.title) }
                                @if j.featured != 0 { span class="pill pill-featured" { "Featured" } }
                            }
                            p class="job-summary" { (j.description.split("\n\n").next().unwrap_or_default()) }
                            (meta(j))
                            @let tags = j.tags_list();
                            @if !tags.is_empty() {
                                div class="pills" { @for t in tags.iter().take(6) { span class="pill" { (t) } } }
                            }
                            span class="muted small" { "Posted " time datetime=(j.posted_at) { (date(&j.posted_at)) } }
                        }
                    }
                }
            }
        }
    }
}

fn schema(value: serde_json::Value) -> Markup {
    html! {script type="application/ld+json" { (maud::PreEscaped(value.to_string().replace('<',"\\u003c"))) } }
}
pub fn show(j: &Job, related: &[Job], base: &str) -> Markup {
    use serde_json::json;
    let mut posting = json!({"@context":"https://schema.org","@type":"JobPosting","title":j.title,"description":j.description,"datePosted":j.posted_at,"url":format!("{base}/jobs/{}",j.slug),"hiringOrganization":{"@type":"Organization","name":j.company}});
    if j.salary_min.is_some() || j.salary_max.is_some() {
        let mut value = json!({"@type":"QuantitativeValue","unitText":j.salary_period.to_uppercase()});
        if let Some(min) = j.salary_min {
            value["minValue"] = json!(min);
        }
        if let Some(max) = j.salary_max {
            value["maxValue"] = json!(max);
        }
        posting["baseSalary"] = json!({"@type":"MonetaryAmount","currency":j.salary_currency,"value":value});
    }
    if let Some(logo) = &j.logo_url {
        posting["hiringOrganization"]["logo"] = json!(logo);
    }
    if let Some(end) = &j.expires_at {
        posting["validThrough"] = json!(end);
    }
    if let Some(loc) = &j.location {
        if j.workplace == "remote" {
            posting["applicantLocationRequirements"] = json!({"@type":"Place","name":loc});
        } else {
            posting["jobLocation"] = json!({"@type":"Place","address":loc});
        }
    }
    if j.workplace == "remote" {
        posting["jobLocationType"] = json!("TELECOMMUTE");
    }

    html! {
        section class="page" {
            (schema(posting)) nav class="small muted" aria-label="Breadcrumb" { a href="/jobs" { "Jobs" } " / " (j.company) }
            header class="project-head" { (logo(j))
                div {
                    h1 { (j.title) }
                    p class="tagline-lg" { (j.company) }
                }
                div class="project-actions" {
                    a class="btn btn-primary" href=(j.url) rel="noopener nofollow" target="_blank" { "Apply on employer site ↗" }
                }
            }
            div class="project-body" {
                div class="prose" {
                    @for para in j.description.split("\n\n") { p { (para.trim()) } }
                    @if let Some(src) = j.source_url.as_deref().filter(|s| !s.is_empty()) {
                        p class="muted small" { "Source: " a href=(src) rel="noopener nofollow" { (j.source_name.as_deref().unwrap_or(src)) } }
                    }
                }
                aside class="project-meta" {
                    (meta(j))
                    @let tags = j.tags_list();
                    @if !tags.is_empty() {
                        h3 { "Tags" }
                        div class="pills" { @for t in tags { span class="pill" { (t) } } }
                    }
                    p class="muted small" { "Posted " time datetime=(j.posted_at) { (date(&j.posted_at)) } }
                }
            }
            @if !related.is_empty() {
                section class="related" {
                    h2 { "More Rust jobs" }
                    div class="grid" {
                        @for r in related {
                            a class="card card-compact" href={ "/jobs/" (r.slug) } {
                                h3 { (r.title) }
                                p class="muted" { (r.company) " · " (workplace_label(&r.workplace)) }
                            }
                        }
                    }
                }
            }
        }
    }
}
