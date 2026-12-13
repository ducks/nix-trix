use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use nix_trix::{
    catalogue,
    config::Config,
    db::{self, Filter, Validation},
    render, web,
};
use std::path::Path;
use tower::ServiceExt;

fn app() -> web::Shared {
    let c = Config::load(Path::new("config/site.toml")).unwrap();
    let mut db = db::open(Path::new(":memory:")).unwrap();
    db::reindex(&mut db, &catalogue::load(Path::new("trix")).unwrap()).unwrap();
    web::App::new(c, db)
}
#[test]
fn search_filters_and_punctuation_are_data() {
    let a = app();
    let c = a.db.lock().unwrap();
    let rows = db::search(
        &c,
        &Filter {
            q: "SQLite".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(rows.iter().any(|r| r.meta.slug == "sqlite-before-restic"));
    for q in [
        "\"",
        "' OR 1=1 --",
        "*",
        "title:sqlite",
        "AND",
        "()",
        "nix-shell",
    ] {
        db::search(
            &c,
            &Filter {
                q: q.into(),
                ..Default::default()
            },
        )
        .unwrap();
    }
    let rows = db::search(
        &c,
        &Filter {
            platform: "aarch64-darwin".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| !r.meta.nixos_required));
    assert!(
        db::search(
            &c,
            &Filter {
                q: "x".repeat(513),
                ..Default::default()
            }
        )
        .is_err()
    );
}
#[test]
fn reindex_preserves_reviews_and_is_atomic() {
    let a = app();
    let mut c = a.db.lock().unwrap();
    assert!(
        db::submit(
            &c,
            "https://example.org/technique#one",
            "Useful technique",
            "test"
        )
        .unwrap()
    );
    assert!(
        !db::submit(
            &c,
            "https://example.org/technique#two",
            "Same source",
            "test"
        )
        .unwrap()
    );
    let recipes = catalogue::load(Path::new("trix")).unwrap();
    let mut duplicate = recipes.clone();
    duplicate.push(recipes[0].clone());
    assert!(db::reindex(&mut c, &duplicate).is_err());
    assert_eq!(
        db::search(&c, &Filter::default()).unwrap().len(),
        recipes.len()
    );
    db::reindex(&mut c, &recipes[..1]).unwrap();
    assert_eq!(db::search(&c, &Filter::default()).unwrap().len(), 1);
    assert_eq!(
        c.query_row("SELECT count(*) FROM candidates", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
}
#[test]
fn evidence_expires_and_never_promotes_evaluation_to_runtime() {
    let a = app();
    let c = a.db.lock().unwrap();
    let mut r = db::get(&c, "sandbox-writable-state").unwrap().unwrap();
    assert_eq!(db::status(&r, &[], 90), "Untested");
    let v = Validation {
        status: "Evaluation passed".into(),
        method: "eval".into(),
        checked_at: chrono::Utc::now().to_rfc3339(),
        content_hash: r.content_hash.clone(),
        environment: "test fixture".into(),
        summary: "attribute values only".into(),
    };
    db::record(&c, &r.meta.slug, &v).unwrap();
    assert_eq!(
        db::status(&r, std::slice::from_ref(&v), 90),
        "Evaluation passed"
    );
    r.content_hash.push('x');
    assert_eq!(db::status(&r, std::slice::from_ref(&v), 90), "Stale");
    r.content_hash = v.content_hash.clone();
    let mut old = v;
    old.checked_at = "2000-01-01T00:00:00Z".into();
    assert_eq!(db::status(&r, &[old], 90), "Stale");
}
#[test]
fn hostile_markdown_cannot_emit_scripts_or_active_links() {
    let html = render::markdown(
        "<script>alert(1)</script>\n\n[bad](javascript:alert%281%29)\n\n![track](https://tracker.invalid/pixel)\n\n<img onerror=x src=x>",
    );
    assert!(!html.contains("<script"));
    assert!(!html.contains("javascript:"));
    assert!(!html.contains("onerror"));
    assert!(!html.contains("tracker.invalid"));
    assert_eq!(render::escape("<\"&'"), "&lt;&quot;&amp;&#39;");
}
#[test]
fn private_paths_and_unsafe_urls_are_rejected() {
    for url in [
        "file:///etc/passwd",
        "https://user:secret@example.org",
        "javascript:alert(1)",
    ] {
        assert!(!catalogue::http_url(url));
    }
    for slug in ["../secret", "a/b", "UPPER", ""] {
        assert!(!catalogue::slug(slug));
    }
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("sample");
    std::fs::create_dir(&dir).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc/passwd", dir.join("metadata.toml")).unwrap();
        assert!(catalogue::load(temp.path()).is_err());
    }
}
#[tokio::test]
async fn routes_fragments_api_feeds_and_missing_pages() {
    let router = web::router(app());
    for (url, code, marker) in [
        ("/", 200, "Declarative mischief."),
        ("/?q=SQLite", 200, "Snapshot SQLite"),
        ("/trix/sandbox-writable-state", 200, "From the source"),
        ("/api/v1/trix?q=sqlite", 200, "validation_status"),
        ("/feed.xml", 200, "<rss"),
        ("/atom.xml", 200, "<feed"),
        ("/trix/no-such-trick", 404, "No trick here"),
        ("/api/v1/trix/no-such-trick", 404, "not_found"),
        ("/healthz", 200, "recipes"),
    ] {
        let response = router
            .clone()
            .oneshot(Request::builder().uri(url).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), code, "{url}");
        assert!(response.headers().contains_key("content-security-policy"));
        let body = String::from_utf8(
            response
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert!(body.contains(marker), "{url}: {marker}");
    }
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/?q=sqlite")
                .header("HX-Request", "true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        response
            .headers()
            .get("vary")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("HX-Request")
    );
    let body = String::from_utf8(
        response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(body.starts_with("<section id='results'"));
    assert!(!body.contains("<!doctype"));
    let response = router
        .oneshot(
            Request::builder()
                .uri("/random")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
    assert!(
        response
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("/trix/")
    );
}
#[tokio::test]
async fn submissions_are_review_only_and_have_limits() {
    let state = app();
    let router = web::router(state.clone());
    for (data, status) in [
        ("url=https%3A%2F%2Fexample.org%2Fnix&title=Useful", 202),
        ("url=file%3A%2F%2F%2Fetc%2Fpasswd&title=Bad", 400),
        ("url=https%3A%2F%2Fexample.org&title=Bad&website=bot", 400),
    ] {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/submit")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from(data))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), status);
    }
    {
        let c = state.db.lock().unwrap();
        assert_eq!(
            c.query_row("SELECT status FROM candidates", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "pending"
        );
    }
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/submit")
                .header("content-type", "application/x-www-form-urlencoded")
                .header("origin", "https://attacker.invalid")
                .body(Body::from("url=https%3A%2F%2Fexample.org&title=No"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    for _ in 0..20 {
        let _ = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/submit")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("url=https%3A%2F%2Fexample.org%2Fx&title=Useful"))
                    .unwrap(),
            )
            .await
            .unwrap();
    }
    let response = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/submit")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("url=https%3A%2F%2Fexample.org%2Fy&title=Useful"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn pages_export_is_complete_and_never_reads_operational_state() {
    let tmp = tempfile::tempdir().unwrap();
    let output = tmp.path().join("site");
    let mut c = Config::load(Path::new("config/pages.toml")).unwrap();
    c.database = "/must-not-open/private-operational.sqlite".into();
    c.repository_url = "https://github.com/example/nix-trix".into();
    let count = nix_trix::export::export(&c, &output, Some(Path::new("evidence")))
        .await
        .unwrap();
    assert_eq!(count, catalogue::load(Path::new("trix")).unwrap().len());
    let html = std::fs::read_to_string(output.join("index.html")).unwrap();
    assert!(html.contains("data-static-search"));
    assert!(!html.contains("hx-get="));
    assert!(!html.contains("htmx.min.js"));
    assert!(html.contains("/static/search.js"));
    assert!(html.contains("wizard.png"));
    let submit = std::fs::read_to_string(output.join("submit/index.html")).unwrap();
    assert!(submit.contains("issues/new?template=suggest-trick.yml"));
    assert!(!submit.contains("method='post'"));
    assert_eq!(
        std::fs::read_to_string(output.join("CNAME")).unwrap(),
        "nix-trix.dev\n"
    );
    let detail: serde_json::Value = serde_json::from_slice(
        &std::fs::read(output.join("api/v1/trix/sandbox-writable-state.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        detail["validation_history"][0]["status"],
        "Evaluation passed"
    );
    for name in [
        "404.html",
        "feed.xml",
        "atom.xml",
        "random/index.html",
        "about/index.html",
        "robots.txt",
        "sitemap.xml",
        "search-index.json",
        ".nojekyll",
    ] {
        assert!(output.join(name).exists(), "{name}");
    }
    assert!(nix_trix::export::export(&c, &output, None).await.is_err());
}
