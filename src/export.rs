//! Static publication boundary: only canonical content and explicitly exported
//! public evidence are read. Operational SQLite never enters a Pages artifact.
use crate::{catalogue, config::Config, db, render, web};
use anyhow::{Result, ensure};
use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tower::ServiceExt;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicEvidence {
    pub slug: String,
    pub record: db::Validation,
}

fn static_html(html: String) -> String {
    html.replace("<script src=\"/static/htmx.min.js\" defer></script>", "<script src=\"/static/search.js\" defer></script>")
        .replace(" hx-get=\"/\" hx-target=\"#results\" hx-swap=\"outerHTML\" hx-push-url=\"true\"", "")
        .replace("<form class=\"search\"", "<noscript><p class='muted'>Search and filters need JavaScript on this static site. All recipes remain readable below.</p></noscript><form data-static-search class=\"search\"")
        .replace("href='/api/v1/trix'", "href='/api/v1/trix/index.json'")
}
fn write(root: &Path, name: &str, bytes: impl AsRef<[u8]>) -> Result<()> {
    let p = root.join(name);
    std::fs::create_dir_all(p.parent().unwrap())?;
    std::fs::write(p, bytes)?;
    Ok(())
}

pub async fn export(config: &Config, output: &Path, evidence: Option<&Path>) -> Result<usize> {
    // Never recursively erase an operator-supplied directory.
    ensure!(
        !output.exists(),
        "output already exists; choose a fresh output directory"
    );
    let recipes = catalogue::load(Path::new(&config.content))?;
    let mut conn = db::open(Path::new(":memory:"))?;
    db::reindex(&mut conn, &recipes)?;
    if let Some(directory) = evidence {
        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            ensure!(
                entry.file_type()?.is_file() && !entry.file_type()?.is_symlink(),
                "unsafe evidence file"
            );
            ensure!(entry.metadata()?.len() < 65536, "oversized evidence file");
            if entry.path().extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let record: PublicEvidence =
                serde_json::from_str(&std::fs::read_to_string(entry.path())?)?;
            db::record(&conn, &record.slug, &record.record)?;
        }
    }
    let state = web::App::new(config.clone(), conn);
    let router = web::router(state.clone());
    std::fs::create_dir_all(output)?;
    let mut routes = vec![
        ("/".to_owned(), "index.html".to_owned()),
        ("/about".into(), "about/index.html".into()),
        ("/feed.xml".into(), "feed.xml".into()),
        ("/atom.xml".into(), "atom.xml".into()),
        ("/api/v1/trix".into(), "api/v1/trix/index.json".into()),
    ];
    for r in &recipes {
        routes.push((
            format!("/trix/{}", r.meta.slug),
            format!("trix/{}/index.html", r.meta.slug),
        ));
        routes.push((
            format!("/api/v1/trix/{}", r.meta.slug),
            format!("api/v1/trix/{}.json", r.meta.slug),
        ));
    }
    for (url, file) in routes {
        let response = router
            .clone()
            .oneshot(Request::builder().uri(url).body(Body::empty())?)
            .await?;
        ensure!(response.status().is_success(), "failed to render {file}");
        let body = response.into_body().collect().await?.to_bytes();
        if file.ends_with(".html") {
            write(
                output,
                &file,
                static_html(String::from_utf8(body.to_vec())?),
            )?;
        } else {
            write(output, &file, body)?;
        }
    }
    let conn = state.db.lock().unwrap();
    let index=recipes.iter().map(|r| {
        let history=db::history(&conn,&r.meta.slug)?;
        Ok(serde_json::json!({"slug":r.meta.slug,"title":r.meta.title,"description":r.meta.description,"body":format!("{} {}",r.meta.problem,r.markdown),"category":r.meta.category,"tags":r.meta.tags,"difficulty":r.meta.difficulty,"platforms":r.meta.platforms,"published":r.meta.published,"featured":r.meta.featured,"validation_status":db::status(r,&history,config.stale_days),"checked_at":history.first().map(|v|v.checked_at.as_str())}))
    }).collect::<Result<Vec<_>>>()?;
    write(output, "search-index.json", serde_json::to_vec(&index)?)?;
    for (name, data) in [
        (
            "style.css",
            include_bytes!("../static/style.css").as_slice(),
        ),
        ("app.js", include_bytes!("../static/app.js").as_slice()),
        (
            "search.js",
            include_bytes!("../static/search.js").as_slice(),
        ),
        (
            "wizard.png",
            include_bytes!("../static/wizard.png").as_slice(),
        ),
    ] {
        write(output, &format!("static/{name}"), data)?;
    }
    let submit = if config.repository_url.is_empty() {
        "<p>Source suggestions open when the public repository is connected. No form on this static site sends or stores data.</p>".into()
    } else {
        format!(
            "<p>Share a public source and explain the useful technique. Suggestions become GitHub issues for editorial review; nothing is published automatically.</p><p><a class='button' href='{}/issues/new?template=suggest-trick.yml'>Suggest a trick on GitHub ↗</a></p><p class='muted'>GitHub requires an account to submit an issue. Never include private configuration, credentials or infrastructure details.</p>",
            render::escape(config.repository_url.trim_end_matches('/'))
        )
    };
    write(
        output,
        "submit/index.html",
        static_html(render::page(
            config,
            "Suggest a trick",
            &format!(
                "<section class='narrow prose'><p class='eyebrow'>LEAVE A TRAIL</p><h1>Know a good trick?</h1>{submit}</section>"
            ),
        )),
    )?;
    write(
        output,
        "random/index.html",
        static_html(render::page(
            config,
            "Surprise me",
            "<section class='narrow prose' data-random><p class='eyebrow'>TAKE A DETOUR</p><h1>One moment of mischief…</h1><p id='random-status'>Choosing a trick from the collection.</p><noscript><p>Random selection needs JavaScript. <a href='/'>Browse every trick →</a></p></noscript></section>",
        )),
    )?;
    write(
        output,
        "404.html",
        static_html(render::page(
            config,
            "Not found",
            "<section class='narrow prose'><h1>No trick here.</h1><a href='/'>Back to the collection →</a></section>",
        )),
    )?;
    write(output, ".nojekyll", "")?;
    let url = url::Url::parse(&config.base_url)?;
    if let Some(host) = url
        .host_str()
        .filter(|h| *h != "localhost" && *h != "127.0.0.1")
    {
        write(output, "CNAME", format!("{host}\n"))?;
    }
    let base = config.base_url.trim_end_matches('/');
    write(
        output,
        "sitemap.xml",
        format!(
            "<?xml version='1.0' encoding='UTF-8'?><urlset xmlns='http://www.sitemaps.org/schemas/sitemap/0.9'><url><loc>{}</loc></url>{}</urlset>",
            render::escape(base),
            recipes
                .iter()
                .map(|r| format!(
                    "<url><loc>{}/trix/{}/</loc></url>",
                    render::escape(base),
                    r.meta.slug
                ))
                .collect::<String>()
        ),
    )?;
    write(
        output,
        "robots.txt",
        format!("User-agent: *\nAllow: /\nSitemap: {base}/sitemap.xml\n"),
    )?;
    Ok(recipes.len())
}
