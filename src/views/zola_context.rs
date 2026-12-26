//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const RELEASE: &str = "https://github.com/getzola/zola/releases/tag/v0.23.6";
const INSTALL: &str = "https://www.getzola.org/documentation/getting-started/installation/";
const CHANGELOG: &str = "https://github.com/getzola/zola/blob/v0.23.6/CHANGELOG.md";
const TERA_MIGRATION: &str = "https://github.com/Keats/tera/blob/master/MIGRATION.md";
const DEPLOY: &str = "https://www.getzola.org/documentation/deployment/overview/";
const GALLERY: &str = "https://www.getzola.org/themes/";
const THEMES_REPO: &str = "https://github.com/getzola/themes/tree/8c725333e2e845ceecd28b1ffde304408240e37c";

// The exact files we built with Zola 0.23.6 on December 26, 2026.
const INDEX_TEMPLATE: &str = r#"<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>{{ config.title }}</title></head>
<body>
<h1>{{ config.title }}</h1>
{% set blog = get_section(path="blog/_index.md") %}
{% for post in blog.pages %}
<p><a href="{{ post.permalink }}">{{ post.title }}</a></p>
{% endfor %}
</body>
</html>"#;
const PAGE_TEMPLATE: &str = r#"<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>{{ page.title }}</title></head>
<body>
<h1>{{ page.title }}</h1>
{{ page.content | safe }}
</body>
</html>"#;
const SECTION: &str = r#"+++
title = "Blog"
sort_by = "date"
+++"#;
const POST: &str = r#"+++
title = "Hello"
date = 2026-12-26
+++

First post."#;
const COMPONENT: &str = r#"{# templates/components.html #}
{% component youtube(id) %}
<iframe src="https://www.youtube.com/embed/{{ id }}" title="Video"></iframe>
{% endcomponent youtube %}

{# in a post #}
{{ <youtube id="dQw4w9WgXcQ" /> }}"#;
const HIGHLIGHTING: &str = "[markdown.highlighting]
theme = \"github-light\"";

fn outbound(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="zola"
            data-ph-capture-attribute-bwr-surface="zola_start"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose zola-context" aria-labelledby="zola-start" {
            h2 id="zola-start" { "Start a blog with Zola 0.23" }
            p {
                "You don't write any Rust to use Zola. Posts are Markdown files, and page layouts are HTML templates in Tera, a template language close to Jinja2. "
                (outbound(INSTALL, "docs_visit", "Install it")) " from Homebrew, winget or your Linux package manager, or download the single binary from the "
                (outbound(RELEASE, "release_visit", "v0.23.6 release")) "."
            }
            p {
                "Run " code { "zola init myblog" } " and accept the defaults. The new site is empty: it has a " code { "zola.toml" }
                " and folders, but no templates or theme. Add " code { "title = \"My site\"" } " under " code { "base_url" } " in " code { "zola.toml" }
                ", then create these four files."
            }
            p { code { "templates/index.html" } " is the home page and lists the posts:" }
            pre { code { (INDEX_TEMPLATE) } }
            p { code { "templates/page.html" } " is a single post:" }
            pre { code { (PAGE_TEMPLATE) } }
            p { code { "content/blog/_index.md" } " makes the folder a section, newest post first:" }
            pre { code { (SECTION) } }
            p { code { "content/blog/hello.md" } " is the first post:" }
            pre { code { (POST) } }
            p {
                code { "zola serve" } " previews the site at " code { "http://127.0.0.1:1111" } " and rebuilds when you save. Before publishing, set " code { "base_url" }
                " to your real address, because Zola writes it into the links. " code { "zola build" } " then puts the finished site in " code { "public" }
                ", ready for " a href=(DEPLOY) { "any static host" } "."
            }

            h2 id="zola-errors" { "Errors you'll get from older Zola tutorials" }
            p {
                "Zola 0.22 (January 2026) replaced the syntax highlighter, and 0.23 (August 2026) moved to Tera 2 and removed shortcodes. "
                "Instructions written before then often stop the build. We reproduced each of these on 0.23.6:"
            }
            dl class="zola-errors" {
                dt { code { "unknown field `highlight_code`" } }
                dd {
                    p { "Delete " code { "highlight_code" } " and " code { "highlight_theme" } ", and name a theme in its own block. The old theme names are gone too: " code { "base16-ocean-dark" } " now fails with \"does not exist\"." }
                    pre { code { (HIGHLIGHTING) } }
                }
                dt { code { "unknown field `generate_feed`" } }
                dd { p { "Rename it to " code { "generate_feeds" } ". Likewise, " code { "feed_filename" } " became a list called " code { "feed_filenames" } "." } }
                dt { code { "Unknown function `youtube`" } }
                dd {
                    p { "The post calls a shortcode, and files in " code { "templates/shortcodes" } " no longer define any. Write a component instead. It works in posts and templates without an import:" }
                    pre { code { (COMPONENT) } }
                }
                dt { code { "Unknown tag" } " at " code { "{% import %}" } " or " code { "{% macro %}" } }
                dd { p { "Tera 2 has no macros. Turn them into components as well. A shortcode with a closing " code { "{% end %}" } " gives the same error." } }
                dt { code { "Found `.` but expected %}" } }
                dd { p { "A loop can't read " code { "get_section(…).pages" } " directly any more. Save the section with " code { "{% set %}" } " first, as in the home page above." } }
                dt { code { "Variable `secrets` is not defined" } }
                dd {
                    p {
                        "Zola now treats every post as a template, including its code blocks, so a GitHub Actions example containing " code { "${{ secrets.TOKEN }}" }
                        " breaks the build. Put " code { "{% raw %}" } " and " code { "{% endraw %}" } " around it. If your posts never use template code, add "
                        code { "skip_content_templating = [\"**/*.md\"]" } " near the top of " code { "zola.toml" } " to turn this off."
                    }
                }
            }
            p {
                "The " a href=(CHANGELOG) { "changelog" } " and " a href=(TERA_MIGRATION) { "Tera's migration guide" } " cover the rest."
            }

            h2 id="zola-themes" { "Which Zola themes still work?" }
            p {
                strong { "Pick one from the " (outbound(GALLERY, "docs_visit", "gallery on getzola.org")) ". " }
                "It leaves out themes that don't build on the current version, and all 58 it listed on December 26 built for us on 0.23.6."
            }
            p {
                "Themes found elsewhere are a gamble. We built the demo site of every theme in "
                a href=(THEMES_REPO) { "Zola's theme repository" } " that comes with a config file: 63 of 151 worked and 88 stopped with an error. "
                "Hyde, Even, After Dark, Book, AdiDoks and Terminimal were among the 88."
            }
            ul {
                li { "66 of them stopped at a setting Zola has removed. Deleting the old highlighting settings was enough for only 11; most then hit another removed setting or old template code." }
                li { "42 of the 88 built on Zola 0.21.0 or 0.22.1. If you have to keep an old theme, stay on the version it was made for until it is updated." }
                li { "A working theme can still need settings from its own demo config. In a new site, Serene stopped until we copied over two settings for its 404 page, while tabi built straight away." }
            }
            p class="muted" {
                "Tested on Linux with the official 0.23.6, 0.22.1 and 0.21.0 downloads on " time datetime="2026-12-26" { "December 26, 2026" }
                ". A theme counts as working if its demo builds; we did not review how it looks. At least two of the 88, Block and Zulqer, need files their repository leaves out rather than a fix for 0.23."
            }
        }
    }
}
