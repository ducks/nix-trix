use crate::{
    catalogue::Recipe,
    config::Config,
    db::{Filter, Validation},
};
use pulldown_cmark::{Event, Options, Parser, Tag};

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
pub fn markdown(s: &str) -> String {
    let events = Parser::new_ext(s, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH)
        .filter_map(|e| match e {
            Event::Html(_) | Event::InlineHtml(_) => None,
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => Some(Event::Start(Tag::Link {
                link_type,
                dest_url: if crate::catalogue::http_url(&dest_url) || dest_url.starts_with('#') {
                    dest_url
                } else {
                    "#".into()
                },
                title,
                id,
            })),
            Event::Start(Tag::Image {
                link_type,
                title,
                id,
                ..
            }) => Some(Event::Start(Tag::Image {
                link_type,
                dest_url: "".into(),
                title,
                id,
            })),
            other => Some(other),
        });
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, events);
    out
}
pub fn page(c: &Config, title: &str, body: &str) -> String {
    let contribution = if c.repository_url.is_empty() {
        "<a href='/about#contribute'>Contribute</a>".into()
    } else {
        format!("<a href='{}'>Contribute ↗</a>", escape(&c.repository_url))
    };
    format!(
        r##"<!doctype html><html lang="en" data-theme="dark"><head><meta charset="utf-8"><meta name="htmx-config" content='{{"includeIndicatorStyles":false,"allowEval":false,"allowScriptTags":false}}'><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="description" content="{}"><title>{} · {}</title><link rel="icon" type="image/png" href="/static/wizard.png"><link rel="stylesheet" href="/static/style.css"><link rel="alternate" type="application/rss+xml" href="/feed.xml" title="Latest tricks"><link rel="alternate" type="application/atom+xml" href="/atom.xml" title="Latest tricks"><script src="/static/app.js" defer></script><script src="/static/htmx.min.js" defer></script></head><body><a class="skip" href="#main">Skip to content</a><header><a class="wordmark" href="/"><img class="brand-wizard" src="/static/wizard.png" width="56" height="56" alt="Wizard casting a Nix spell"> {}</a><nav aria-label="Main"><a href="/">Field guide</a><a href="/random">Surprise me ↗</a>{}<button id="theme" type="button" aria-label="Switch color theme">◐ <span>Theme</span></button></nav></header><main id="main">{}</main><footer><span>{} <span class="muted">/</span> {}</span><div><a href="/about">About &amp; evidence</a><a href="/submit">Suggest a trick</a><a href="/feed.xml">RSS</a><a href="{}">A Moist project ↗</a></div></footer></body></html>"##,
        escape(&c.description),
        escape(title),
        escape(&c.name),
        escape(&c.name),
        contribution,
        body,
        escape(&c.name),
        escape(&c.tagline),
        escape(&c.project_url)
    )
}
pub fn badge(status: &str) -> String {
    let class = match status {
        "Verified" | "Manually verified" => "verified",
        "Failed" => "failed",
        "Stale" => "stale",
        _ => "neutral",
    };
    format!(
        "<span class='badge {class}'><span aria-hidden='true'>●</span> {}</span>",
        escape(status)
    )
}
pub fn card(r: &Recipe, status: &str, index: usize) -> String {
    format!(
        "<article class='card'><div class='eyebrow'><span>{:02} / {}</span><span>{}</span></div><h3><a href='/trix/{}'>{} <span aria-hidden='true'>↗</span></a></h3><p>{}</p><div class='card-bottom'>{}<span class='muted'>{}</span></div></article>",
        index + 1,
        escape(&r.meta.category),
        escape(&r.meta.difficulty),
        escape(&r.meta.slug),
        escape(&r.meta.title),
        escape(&r.meta.description),
        badge(status),
        escape(
            &r.meta
                .tags
                .iter()
                .take(2)
                .map(|t| format!("#{t}"))
                .collect::<Vec<_>>()
                .join(" ")
        )
    )
}
pub fn results(recipes: &[(Recipe, String)], f: &Filter) -> String {
    let heading = if !f.q.is_empty() {
        format!("Results for “{}”", escape(&f.q))
    } else {
        match f.sort.as_str() {
            "featured" => "Editor's picks".into(),
            "verified" => "Recently verified".into(),
            _ => "The collection".into(),
        }
    };
    let cards = recipes
        .iter()
        .enumerate()
        .map(|(i, (r, s))| card(r, s, i))
        .collect::<String>();
    format!(
        "<section id='results' aria-live='polite'><div class='section-head'><h2>{heading}</h2><span class='mono muted'>{} tricks</span></div>{}</section>",
        recipes.len(),
        if cards.is_empty() {
            "<div class='empty'><h3>No tricks found. Yet.</h3><p>Try fewer filters or a different phrase.</p><a href='/'>Explore all tricks →</a></div>".into()
        } else {
            format!("<div class='grid'>{cards}</div>")
        }
    )
}
fn select(name: &str, label: &str, values: &[String], selected: &str) -> String {
    format!(
        "<label>{}<select name='{}'><option value=''>All {}</option>{}</select></label>",
        escape(label),
        name,
        escape(label),
        values
            .iter()
            .map(|v| format!(
                "<option value='{}' {}>{}</option>",
                escape(v),
                if v == selected { "selected" } else { "" },
                escape(v)
            ))
            .collect::<String>()
    )
}
pub fn home(c: &Config, all: &[Recipe], recipes: &[(Recipe, String)], f: &Filter) -> String {
    let unique = |values: Vec<String>| {
        values
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    };
    let categories = unique(all.iter().map(|r| r.meta.category.clone()).collect());
    let tags = unique(all.iter().flat_map(|r| r.meta.tags.clone()).collect());
    let platforms = unique(all.iter().flat_map(|r| r.meta.platforms.clone()).collect());
    let filters = format!(
        "{}{}{}{}{}",
        select("category", "categories", &categories, &f.category),
        select("tag", "tags", &tags, &f.tag),
        select(
            "difficulty",
            "difficulties",
            &["beginner".into(), "intermediate".into(), "advanced".into()],
            &f.difficulty
        ),
        select("platform", "platforms", &platforms, &f.platform),
        select(
            "sort",
            "views",
            &["latest".into(), "featured".into(), "verified".into()],
            &f.sort
        )
    );
    let body = format!(
        r##"<section class="intro"><div><p class="eyebrow">A FIELD GUIDE TO USEFUL NIX</p><h1>{}</h1><p class="lede">{}<br><span class="muted">Nix search tells you what exists.<br class="mobile-break"> We tell you what you can do with it.</span></p></div><div class="index-stamp"><span aria-hidden="true">&#123; … &#125;</span><small>{:02} techniques<br>curated, attributed, open</small></div></section><form class="search" action="/" method="get" hx-get="/" hx-target="#results" hx-swap="outerHTML" hx-push-url="true"><label class="search-label" for="q">Find your next trick</label><div class="search-row"><span aria-hidden="true">⌕</span><input id="q" name="q" type="search" maxlength="512" placeholder="Try remote builds, flakes, SQLite…" value="{}"><button type="submit">Search <span aria-hidden="true">↵</span></button></div><div class="filters">{}</div></form><div class="browse-links"><span class="mono muted">TAKE A DETOUR</span><a href="/?sort=featured">Editor's picks ↗</a><a href="/?sort=latest">Latest additions ↗</a><a href="/?sort=verified">Recently verified ↗</a></div>{}<aside class="callout"><span class="mark" aria-hidden="true">↳</span><div><h2>Found a clever way to Nix?</h2><p>The best tricks tend to hide in someone's config. Help bring them into the open.</p></div><a class="button" href="/submit">Suggest a source →</a></aside>"##,
        escape(&c.tagline),
        escape(&c.description),
        all.len(),
        escape(&f.q),
        filters,
        results(recipes, f)
    );
    page(c, "Field guide", &body)
}
pub fn detail(
    c: &Config,
    r: &Recipe,
    history: &[Validation],
    related: &[(Recipe, String)],
) -> String {
    let m = &r.meta;
    let state = crate::db::status(r, history, c.stale_days);
    let sources = m
        .source_urls
        .iter()
        .enumerate()
        .map(|(i, u)| {
            format!(
                "<li><a href='{}' rel='noreferrer'>{} ↗</a></li>",
                escape(u),
                escape(
                    m.source_authors
                        .get(i)
                        .map(String::as_str)
                        .unwrap_or("Source reference")
                )
            )
        })
        .collect::<String>();
    let checks = if history.is_empty() {
        "<p>No validation run has been recorded for this recipe.</p>".into()
    } else {
        history.iter().map(|v|format!("<div class='evidence'>{}<time>{}</time><p>{}</p><small>{} · {}</small><details><summary>Content fingerprint</summary><code>{}</code></details></div>",badge(&v.status),escape(&v.checked_at),escape(&v.summary),escape(&v.method),escape(&v.environment),escape(&v.content_hash))).collect::<String>()
    };
    let contribute = if c.repository_url.is_empty() {
        "<a href='/about#contribute'>How to contribute →</a>".into()
    } else {
        format!(
            "<a href='{}/tree/main/trix/{}'>Improve this recipe on GitHub ↗</a>",
            escape(c.repository_url.trim_end_matches('/')),
            escape(&m.slug)
        )
    };
    let tags = m
        .tags
        .iter()
        .map(|t| {
            format!(
                "<a class='tag' href='/?tag={}'>{}</a>",
                url::form_urlencoded::byte_serialize(t.as_bytes()).collect::<String>(),
                escape(t)
            )
        })
        .collect::<String>();
    let body = format!(
        "<a class='back' href='/'>← The collection</a><div class='detail-heading'><p class='eyebrow'>{} / {}</p><h1>{}</h1><p class='lede'>{}</p><div class='tags'>{}{}</div></div><div class='detail-layout'><article class='prose'><h2>The problem</h2><p>{}</p>{}<section class='example'><div class='section-head'><h2>Try it</h2><button class='copy' data-copy='example-code' type='button'>Copy code</button></div><p class='mono muted'>{}</p><pre><code id='example-code'>{}</code></pre></section><section id='validation'><h2>Does it actually work?</h2>{}<p>{}</p><p class='muted'>Evaluation checks values. A build checks an artifact. Only a runtime test or a documented manual check establishes the behavior it covers.</p>{}</section></article><aside class='facts'><h2>Field notes</h2><dl><dt>Platforms</dt><dd>{}</dd><dt>Nix</dt><dd>{}</dd><dt>Nixpkgs</dt><dd>{}</dd><dt>NixOS required</dt><dd>{}</dd><dt>Flakes required</dt><dd>{}</dd><dt>Prerequisites</dt><dd>{}</dd><dt>Published</dt><dd>{}</dd><dt>Origin</dt><dd>{}</dd><dt>Example license</dt><dd>{}</dd></dl><h2>From the source</h2><ul>{}</ul><p class='muted'>Source licensing: {}. Examples here are independently written.</p>{}</aside></div><section><div class='section-head'><h2>Follow the thread</h2></div><div class='grid'>{}</div></section>",
        escape(&m.category),
        escape(&m.difficulty),
        escape(&m.title),
        escape(&m.description),
        badge(&state),
        tags,
        escape(&m.problem),
        markdown(&r.markdown),
        escape(&m.example),
        escape(&r.example),
        badge(&state),
        escape(&m.validation_plan),
        checks,
        escape(&m.platforms.join(", ")),
        escape(&m.nix_compatibility),
        escape(&m.nixpkgs_compatibility),
        m.nixos_required,
        m.flakes_required,
        escape(&m.prerequisites.join("; ")),
        escape(&m.published),
        escape(&m.origin),
        escape(&m.license),
        sources,
        escape(&m.source_license),
        contribute,
        related
            .iter()
            .enumerate()
            .map(|(i, (r, s))| card(r, s, i))
            .collect::<String>()
    );
    page(c, &m.title, &body)
}
