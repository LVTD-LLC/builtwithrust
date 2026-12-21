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

fn fact(label: &str, value: &str, path: &str) -> Markup {
    html! { li {span {svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true" {path d=(path) {}} span class="fact-label" {(label)}} span class="value" {(value)} }}
}
fn meta(j: &Job) -> Markup {
    let place = match &j.location {
        Some(l) if j.workplace == "remote" && l.to_ascii_lowercase().starts_with("remote ") => l.clone(),
        Some(l) if j.workplace == "remote" && l.to_ascii_lowercase().ends_with(" (remote)") => {
            format!("Remote · {}", &l[..l.len() - 9])
        }
        Some(l) => format!("{} · {l}", workplace_label(&j.workplace)),
        None => workplace_label(&j.workplace).into(),
    };
    html! {ul class="stats job-facts"{
        (fact("Workplace",&place,"M12 22S4 14 4 9a8 8 0 1 1 16 0c0 5-8 13-8 13z M15 9a3 3 0 1 1-6 0 3 3 0 0 1 6 0"))
        @if let Some(v)=&j.seniority {(fact("Level",v,"M3 19h4v-4H3z M10 19h4V10h-4z M17 19h4V5h-4z"))}
        @if let Some(v)=&j.employment_type {(fact("Type",v,"M3 8h18v13H3z M8 8V4h8v4 M3 13h18"))}
        @if let Some(v)=salary(j){(fact("Pay",&v,"M2 5h20v14H2z M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0"))}
    }}
}
fn logo(j: &Job) -> Markup {
    html! { @if let Some(url)=&j.logo_url {img class="job-logo" src=(url) alt="" width="44" height="44" loading="lazy";} @else {span class="job-monogram" aria-hidden="true"{(j.company.split_whitespace().take(2).filter_map(|s|s.chars().next()).collect::<String>().to_uppercase())}}}
}
#[derive(Default, serde::Deserialize, PartialEq)]
#[serde(default)]
pub struct Filters {
    q: String,
    workplace: String,
    employment_type: String,
    sort: String,
}
impl Filters {
    pub fn active(&self) -> bool {
        self != &Self::default()
    }
    fn matches(&self, j: &Job) -> bool {
        if !(self.workplace.is_empty() || self.workplace == j.workplace)
            || !(self.employment_type.is_empty() || Some(self.employment_type.as_str()) == j.employment_type.as_deref())
        {
            return false;
        }
        if self.q.trim().is_empty() {
            return true;
        }
        // Explicit public-field allowlist: contacts must never become searchable.
        let mut fields = vec![
            j.title.as_str(),
            &j.company,
            &j.description,
            &j.url,
            &j.tags,
            &j.slug,
            &j.workplace,
            workplace_label(&j.workplace),
            &j.salary_currency,
            &j.salary_period,
            &j.posted_at,
        ];
        fields.extend(
            [
                &j.location,
                &j.seniority,
                &j.eligible_region,
                &j.employment_type,
                &j.visa_sponsorship,
                &j.source_name,
                &j.source_url,
                &j.expires_at,
            ]
            .into_iter()
            .filter_map(|v| v.as_deref()),
        );
        let mut hay = fields.join(" ").to_lowercase();
        for n in [j.salary_min, j.salary_max].into_iter().flatten() {
            hay.push_str(&format!(" {n}"));
        }
        if let Some(pay) = salary(j) {
            hay.push_str(&format!(" {}", pay.to_lowercase()));
        }
        let hay = hay.replace('-', " ");
        self.q.to_lowercase().replace('-', " ").split_whitespace().all(|word| hay.contains(word))
    }
}
pub fn index(jobs: &[Job], base: &str, f: &Filters) -> Markup {
    let mut rows: Vec<_> = jobs.iter().filter(|j| f.matches(j)).collect();
    match f.sort.as_str() {
        "newest" => rows.sort_by_key(|j| std::cmp::Reverse((&j.posted_at, j.id))),
        "company" => rows.sort_by_cached_key(|j| (j.company.to_lowercase(), j.title.to_lowercase(), j.id)),
        _ => {} // default SQL order: featured first, then newest
    }
    html! {
        section class="page" {
            (schema(serde_json::json!({"@context":"https://schema.org","@type":"CollectionPage","name":"Rust jobs","url":format!("{base}/jobs"),"mainEntity":{"@type":"ItemList","itemListElement":rows.iter().enumerate().map(|(i,j)|serde_json::json!({"@type":"ListItem","position":i+1,"url":format!("{base}/jobs/{}",j.slug)})).collect::<Vec<_>>()}})))
            h1 { "Rust jobs" }
            p class="lede" { "Companies hiring Rust engineers. Each opening links to the employer's own posting." }
            form class="job-filters" action="/jobs" method="get" role="search" {
                label {"Search postings" input type="search" name="q" value=(f.q) placeholder="Title, skills, company…" ;}
                label {"Workplace" select name="workplace" {option value="" {"All workplaces"} @for v in ["remote","hybrid","onsite"] {option value=(v) selected[f.workplace==v] {(workplace_label(v))}}}}
                label {"Employment" select name="employment_type" {option value="" {"All types"} @for &v in crate::db::EMPLOYMENT_TYPES {option value=(v) selected[f.employment_type==v] {(v)}}}}
                label {"Sort" select name="sort" {@for (v,label) in [("","Featured first"),("newest","Newest posting"),("company","Company A–Z")]{option value=(v) selected[f.sort==v]{(label)}}}}
                button class="btn btn-primary" type="submit" {"Apply"}
                @if f.active(){ a href="/jobs" {"Clear"} }
            }
            @if f.active() {p class="muted" {(rows.len()) @if rows.len()==1 {" matching opening"} @else {" matching openings"}}}
            @if rows.is_empty() && f.active(){p class="empty" {"No matching roles. Try fewer filters."}} @else if rows.is_empty() {
                p class="empty" { "No open roles right now. Check back soon." }
            } @else {
                div class="grid" {
                    @for j in rows {
                        a class={ "card job-row" @if j.featured != 0 { " card-featured" } } href={ "/jobs/" (j.slug) } {
                            div class="card-head" {
                                (logo(j)) div class="job-heading" {span class="muted small" {(j.company)} h3 { (j.title) }}
                                @if j.featured != 0 { span class="pill pill-featured" { "Featured" } }
                            }
                            (meta(j))
                            @let tags = j.tags_list();
                            @if !tags.is_empty() {
                                div class="pills" { @for t in tags.iter().take(6) { span class="pill" { (t) } } }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn referral_url(raw: &str) -> String {
    let Ok(mut url) = reqwest::Url::parse(raw) else { return raw.to_owned() };
    for (key, value) in [("utm_source", "builtwithrust"), ("utm_medium", "referral"), ("utm_campaign", "jobs")] {
        if !url.query_pairs().any(|(k, _)| k == key) {
            url.query_pairs_mut().append_pair(key, value);
        }
    }
    url.to_string()
}

fn schema(value: serde_json::Value) -> Markup {
    html! {script type="application/ld+json" { (maud::PreEscaped(value.to_string().replace('<',"\\u003c"))) } }
}
// A remote label or a preferred time zone is not a country restriction.
// Only accept a whole country name, never a substring of free-form eligibility.
fn applicant_country(region: &str) -> Option<&'static str> {
    let lower = region.trim().to_ascii_lowercase();
    let name = lower.strip_prefix("remote, ").unwrap_or(&lower);
    let name = name.strip_suffix(" (remote)").unwrap_or(name).trim();
    match name {
        "us" | "usa" | "united states" => Some("United States"),
        "uk" | "gb" | "united kingdom" => Some("United Kingdom"),
        _ => isocountry::CountryCode::iter().map(|c| c.name()).find(|n| n.eq_ignore_ascii_case(name)),
    }
}

// Parse only known office formats. A bare city, a time zone or a remote
// eligibility string is not enough evidence for an office country.
fn office_place(raw: &str) -> Option<serde_json::Value> {
    use serde_json::json;
    const STATES: &str = "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY";
    let parts: Vec<_> = raw.trim().split(',').map(str::trim).collect();
    if parts.iter().any(|s| s.is_empty() || s.contains(['(', ')', '/', ';'])) {
        return None;
    }
    let is_state = |s: &str| STATES.split_whitespace().any(|state| state == s);
    let country = |s: &str| match s {
        "US" | "USA" | "United States" => Some("US"),
        "UK" | "United Kingdom" => Some("GB"),
        "Czech Republic" => Some("CZ"),
        _ => isocountry::CountryCode::iter().find(|c| c.name().eq_ignore_ascii_case(s)).map(|c| c.alpha2()),
    };
    let (last, rest) = parts.split_last()?;
    let (code, fields) =
        if !rest.is_empty() && is_state(last) { ("US", parts.as_slice()) } else { (country(last)?, rest) };
    let mut address = json!({"@type":"PostalAddress","addressCountry":code});
    match fields {
        [] => {}
        [city] if !city.eq_ignore_ascii_case("remote") => address["addressLocality"] = json!(city),
        [city, region] | [_, city, region] => {
            if let [street, _, _] = fields {
                if !street.starts_with(|c: char| c.is_ascii_digit()) {
                    return None;
                }
                address["streetAddress"] = json!(street);
            }
            address["addressLocality"] = json!(city);
            if code == "US"
                && let Some((state, zip)) = region.split_once(' ')
                && is_state(state)
                && zip.len() == 5
                && zip.bytes().all(|b| b.is_ascii_digit())
            {
                address["addressRegion"] = json!(state);
                address["postalCode"] = json!(zip);
            } else {
                address["addressRegion"] = json!(region);
            }
        }
        _ => return None,
    }
    Some(json!({"@type":"Place","address":address}))
}

fn office_locations(location: &str) -> Option<serde_json::Value> {
    let location = location.trim();
    let location = location
        .split_once(" (or ")
        .filter(|(_, s)| s.ends_with(')') && s.contains("remote"))
        .map_or(location, |(office, _)| office);
    let locations = location
        .strip_suffix(')')
        .and_then(|s| s.split_once(" (also "))
        .map_or_else(|| location.to_owned(), |(a, b)| format!("{a};{b}"));
    let mut places: Vec<_> = locations
        .split(';')
        .flat_map(|s| s.split(" / "))
        .flat_map(|s| s.split(" or "))
        .filter_map(office_place)
        .collect();
    match places.len() {
        0 => None,
        1 => places.pop(),
        _ => Some(places.into()),
    }
}

fn job_schema(j: &Job, base: &str) -> Markup {
    use serde_json::json;
    let mut posting = json!({"@context":"https://schema.org","@type":"JobPosting","title":j.title,"description":j.description,"datePosted":j.posted_at,"url":format!("{base}/jobs/{}",j.slug),"hiringOrganization":{"@type":"Organization","name":j.company}});
    if let Some(kind) = &j.employment_type {
        posting["employmentType"] = json!(match kind.as_str() {
            "contract" => "CONTRACTOR".into(),
            "internship" => "INTERN".into(),
            other => other.replace('-', "_").to_uppercase(),
        });
    }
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
    if j.workplace == "remote" {
        // Google requires a country for fully remote jobs. Keep the page but
        // omit JobPosting if we cannot establish one without guessing.
        let region = j.eligible_region.as_deref().or(j.location.as_deref());
        let Some(country) = region.and_then(applicant_country) else {
            return html! {};
        };
        posting["applicantLocationRequirements"] = json!({"@type":"Country","name":country});
        posting["jobLocationType"] = json!("TELECOMMUTE");
    } else if let Some(places) = j.location.as_deref().and_then(office_locations) {
        posting["jobLocation"] = places;
    } else {
        return html! {};
    }
    schema(posting)
}

pub fn show(j: &Job, related: &[Job], base: &str, sponsorship: bool) -> Markup {
    html! {
        section class="page" {
            (job_schema(j, base)) nav class="small muted" aria-label="Breadcrumb" { a href="/jobs" { "Jobs" } " / " (j.company) }
            header class="project-head job-detail-head" { (logo(j))
                div {
                    h1 { (j.title) }
                    p class="tagline-lg" { (j.company) }
                }
                div class="project-actions" {
                    a class="btn btn-primary" href=(referral_url(&j.url)) rel="noopener nofollow" target="_blank" { "Apply on employer site ↗" }

                }
            }
            div class="project-body" {
                div class="prose" {
                    @for para in j.description.split("\n\n") { p { (para.trim()) } }
                    @if let Some(src) = j.source_url.as_deref().filter(|s| !s.is_empty()) {
                        p class="muted small" { "Source: " a href=(referral_url(src)) rel="noopener nofollow" { (j.source_name.as_deref().unwrap_or(src)) } }
                    }
                }
                div class="job-detail-rail" {
                aside class="project-meta job-detail-facts" {
                    h2 {"Role details"}
                    (meta(j))
                    @if let Some(v)=&j.eligible_region {p {"Eligible region: " (v)}}
                    @if let Some(v)=&j.visa_sponsorship {p {"Visa sponsorship: " (v)}}
                    @let tags = j.tags_list();
                    @if !tags.is_empty() {
                        h3 { "Tags" }
                        div class="pills" { @for t in tags { span class="pill" { (t) } } }
                    }
                    p class="muted small" { "Posted " time datetime=(j.posted_at) { (date(&j.posted_at)) } }
                }
                @if sponsorship && j.expires_at.as_ref().is_none_or(|e| e >= &crate::db::now_plus_days(7)) {
                    aside class="job-promo" aria-label="Employer promotion" {
                        span class="job-promo-label" {"For employers"}
                        h2 {"Feature this role"}
                        p {"Highlight this posting at the top of the Rust jobs board for 7 days."}
                        form action="/api/jobs/checkout" method="post" {
                            input type="hidden" name="job_slug" value=(j.slug);
                            button class="btn" type="submit" {"Feature this job · $599"}
                        }
                        small {"One-time payment in USD"}
                    }
                }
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
