//! Browse the published catalog without changing SQL or the cached default hot path.
use crate::db::Project;
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Browse {
    pub q: String,
    pub category: String,
    pub stack: String,
    pub license: String,
    pub source: String,
    pub verified: String,
    pub stars: String,
    pub forks: String,
    /// Latest default-branch commit within this many days.
    pub activity: String,
    pub sort: String,
    pub page: String,
}

impl Browse {
    pub fn normalize(&mut self) {
        self.page = match self.page.parse::<usize>() {
            Ok(n) if n > 1 => n.to_string(),
            _ => String::new(),
        };
        for value in [&mut self.q, &mut self.category, &mut self.stack, &mut self.license] {
            *value = value.trim().chars().take(100).collect();
        }
        for (value, allowed) in [
            (&mut self.source, &["available", "unlisted"][..]),
            (&mut self.verified, &["1"][..]),
            (&mut self.stars, &["under-1000", "1000", "10000"][..]),
            (&mut self.forks, &["100", "1000"][..]),
            (&mut self.activity, &["30", "180", "365"][..]),
            (&mut self.sort, &["recommended", "likes", "stars", "forks", "active", "newest", "name", "gems"][..]),
        ] {
            if !allowed.contains(&value.as_str()) {
                value.clear();
            }
        }
    }

    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    pub fn page_number(&self, total: usize) -> usize {
        self.page.parse::<usize>().unwrap_or(1).clamp(1, total.div_ceil(PAGE_SIZE).max(1))
    }

    /// Preserve every active filter, with percent-encoding supplied by the URL library.
    pub fn page_url(&self, path: &str, page: usize) -> String {
        let mut url = reqwest::Url::parse("https://directory.invalid/").expect("static URL");
        {
            let mut query = url.query_pairs_mut();
            for (key, value) in [
                ("q", &self.q),
                ("category", &self.category),
                ("stack", &self.stack),
                ("license", &self.license),
                ("source", &self.source),
                ("verified", &self.verified),
                ("stars", &self.stars),
                ("forks", &self.forks),
                ("activity", &self.activity),
                ("sort", &self.sort),
            ] {
                if !value.is_empty() && (key != "category" || path == "/") {
                    query.append_pair(key, value);
                }
            }
            if page > 1 {
                query.append_pair("page", &page.to_string());
            }
        }
        match url.query().filter(|q| !q.is_empty()) {
            Some(query) => format!("{path}?{query}#projects"),
            None => format!("{path}#projects"),
        }
    }

    /// Input is already in featured-first order; explicit sorts deliberately override it.
    pub fn apply(&self, projects: &mut Vec<Project>) {
        let query = self.q.to_lowercase();
        // Timestamps are RFC3339 UTC strings, so the cutoff compares as text.
        let active_since = self.activity.parse::<i64>().ok().map(|days| crate::db::now_plus_days(-days));
        let min_forks = self.forks.parse::<i64>().ok();
        projects.retain(|p| {
            let has_source = p.repo_url.as_deref().is_some_and(|s| !s.trim().is_empty());
            (query.is_empty()
                || [&p.name, &p.tagline, &p.description, &p.stack].iter().any(|s| s.to_lowercase().contains(&query)))
                && (self.category.is_empty() || p.category_slug.as_deref() == Some(&self.category))
                && (self.stack.is_empty() || p.stack_list().iter().any(|s| s.trim().eq_ignore_ascii_case(&self.stack)))
                && (self.license.is_empty()
                    || p.license.as_deref().is_some_and(|s| s.trim().eq_ignore_ascii_case(&self.license)))
                && (self.verified.is_empty() || p.is_verified())
                && match self.source.as_str() {
                    "available" => has_source,
                    "unlisted" => !has_source,
                    _ => true,
                }
                && match self.stars.as_str() {
                    "under-1000" => p.stars.is_some_and(|n| (0..1000).contains(&n)),
                    "1000" => p.stars.is_some_and(|n| n >= 1000),
                    "10000" => p.stars.is_some_and(|n| n >= 10000),
                    _ => true,
                }
                && min_forks.is_none_or(|min| p.forks.is_some_and(|n| n >= min))
                && active_since.as_deref().is_none_or(|since| p.last_commit_at.as_deref().is_some_and(|at| at >= since))
                && (self.sort != "gems" || p.stars.is_some_and(|n| (0..10000).contains(&n)))
        });
        if !self.sort.is_empty() && self.sort != "recommended" {
            projects.sort_by_cached_key(|p| (p.name.to_lowercase(), p.slug.clone()));
            // Stable sorts retain alphabetical tie breaks. Unknown values always go last.
            match self.sort.as_str() {
                "likes" => projects.sort_by_key(|p| std::cmp::Reverse(p.likes)),
                "stars" => projects.sort_by_key(|p| std::cmp::Reverse(p.stars)),
                "forks" => projects.sort_by_key(|p| std::cmp::Reverse(p.forks)),
                "active" => projects.sort_by(|a, b| b.last_commit_at.cmp(&a.last_commit_at)),
                "newest" => projects.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
                "gems" => projects.sort_by_key(|p| p.stars),
                _ => {}
            }
        }
    }
}

pub const PAGE_SIZE: usize = 15;

pub struct Facets {
    pub stacks: Vec<String>,
    pub licenses: Vec<String>,
}

impl Facets {
    pub fn from_projects(projects: &[Project]) -> Self {
        let stacks = projects
            .iter()
            .flat_map(Project::stack_list)
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let licenses = projects
            .iter()
            .filter_map(|p| p.license.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Self { stacks, licenses }
    }
}
