//! Runtime configuration, read once from the environment at startup.

use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub site_url: String,
    pub database_url: String,
    pub admin_token: Option<String>,
    pub posthog: Option<PosthogConfig>,
    pub stripe: Option<StripeConfig>,
    pub feature_days: i64,
    pub newsletter: Option<NewsletterConfig>,
    pub sentry_dsn: Option<String>,
    pub sentry_environment: String,
    pub github: GithubConfig,
}

/// GitHub repository sync (stars, forks, latest commit). See `github.rs`.
#[derive(Clone, Debug)]
pub struct GithubConfig {
    /// Run the background refresh while serving.
    pub sync: bool,
    pub api_url: String,
    /// Optional: raises the rate limit from 60 to 5,000 requests an hour.
    pub token: Option<String>,
}

impl Default for GithubConfig {
    fn default() -> Self {
        Self { sync: false, api_url: "https://api.github.com".into(), token: None }
    }
}

#[derive(Clone, Debug)]
pub struct NewsletterConfig {
    pub url: String,
    pub list_uuid: String,
    /// Cloudflare Turnstile. When set, every signup must carry a valid token.
    pub turnstile: Option<TurnstileConfig>,
}

#[derive(Clone, Debug)]
pub struct TurnstileConfig {
    pub site_key: String,
    pub secret_key: String,
    pub verify_url: String,
}

impl TurnstileConfig {
    pub const VERIFY_URL: &'static str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

    fn from_env() -> Option<Self> {
        Some(Self {
            site_key: opt("TURNSTILE_SITE_KEY")?,
            secret_key: opt("TURNSTILE_SECRET_KEY")?,
            verify_url: opt("TURNSTILE_VERIFY_URL").unwrap_or_else(|| Self::VERIFY_URL.into()),
        })
    }
}

#[derive(Clone, Debug)]
pub struct PosthogConfig {
    pub key: String,
    pub host: String,
}

#[derive(Clone, Debug)]
pub struct StripeConfig {
    pub secret_key: String,
    pub webhook_secret: String,
    pub price_id: String,
}

fn opt(name: &str) -> Option<String> {
    env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

impl Config {
    pub fn from_env() -> Self {
        let stripe = match (opt("STRIPE_SECRET_KEY"), opt("STRIPE_WEBHOOK_SECRET"), opt("STRIPE_PRICE_ID")) {
            (Some(secret_key), Some(webhook_secret), Some(price_id)) => {
                Some(StripeConfig { secret_key, webhook_secret, price_id })
            }
            _ => None,
        };
        let posthog = opt("POSTHOG_KEY").map(|key| PosthogConfig {
            key,
            host: opt("POSTHOG_HOST").unwrap_or_else(|| "https://us.i.posthog.com".into()),
        });
        Self {
            bind_addr: opt("BIND_ADDR").unwrap_or_else(|| "0.0.0.0:3000".into()),
            site_url: opt("SITE_URL")
                .unwrap_or_else(|| "http://localhost:3000".into())
                .trim_end_matches('/')
                .to_string(),
            database_url: opt("DATABASE_URL").unwrap_or_else(|| "sqlite://data/builtwithrust.db?mode=rwc".into()),
            admin_token: opt("ADMIN_TOKEN"),
            sentry_dsn: opt("SENTRY_DSN"),
            sentry_environment: opt("SENTRY_ENVIRONMENT").unwrap_or_else(|| "development".into()),
            newsletter: opt("NEWSLETTER_LISTMONK_URL").zip(opt("NEWSLETTER_LIST_UUID")).map(|(url, list_uuid)| {
                NewsletterConfig {
                    url: url.trim_end_matches('/').into(),
                    list_uuid,
                    turnstile: TurnstileConfig::from_env(),
                }
            }),
            github: GithubConfig {
                sync: !matches!(opt("GITHUB_SYNC").as_deref(), Some("off" | "false" | "0")),
                api_url: opt("GITHUB_API_URL").unwrap_or_else(|| GithubConfig::default().api_url),
                token: opt("GITHUB_API_TOKEN"),
            },
            posthog,
            stripe,
            feature_days: 7,
        }
    }

    pub fn payments_enabled(&self) -> bool {
        self.stripe.is_some()
    }
}
