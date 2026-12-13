use crate::{
    catalogue::Recipe,
    config::Config,
    db::{self, Filter},
    render,
};
use axum::{
    Form, Json, Router,
    extract::Request,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use rusqlite::Connection;
use serde::Deserialize;
use std::sync::{Arc, Mutex};

pub struct App {
    pub config: Config,
    pub db: Mutex<Connection>,
    pub submissions: Mutex<(std::time::Instant, u32)>,
}
pub type Shared = Arc<App>;
impl App {
    pub fn new(config: Config, db: Connection) -> Shared {
        Arc::new(Self {
            config,
            db: Mutex::new(db),
            submissions: Mutex::new((std::time::Instant::now(), 0)),
        })
    }
}
type WebResult = Result<Response, WebError>;
pub struct WebError(anyhow::Error);
impl From<anyhow::Error> for WebError {
    fn from(e: anyhow::Error) -> Self {
        Self(e)
    }
}
impl IntoResponse for WebError {
    fn into_response(self) -> Response {
        eprintln!("request failed: {}", self.0);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Something went wrong. Please try again.",
        )
            .into_response()
    }
}
pub fn router(app: Shared) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/trix/{slug}", get(detail))
        .route("/random", get(random))
        .route("/feed.xml", get(rss))
        .route("/atom.xml", get(atom))
        .route("/submit", get(submission_form).post(submit))
        .route("/about", get(about))
        .route("/healthz", get(health))
        .route("/api/v1/trix", get(api_search))
        .route("/api/v1/trix/{slug}", get(api_detail))
        .route("/static/{file}", get(asset))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(8192))
        .layer(middleware::from_fn(security))
        .with_state(app)
}
async fn security(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    for (k, v) in [
        (
            "content-security-policy",
            "default-src 'none'; style-src 'self'; script-src 'self'; connect-src 'self'; img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        ),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("x-frame-options", "DENY"),
    ] {
        r.headers_mut()
            .insert(axum::http::HeaderName::from_static(k), v.parse().unwrap());
    }
    r
}
fn listed(a: &App, recipes: Vec<Recipe>) -> anyhow::Result<Vec<(Recipe, String)>> {
    let c = a.db.lock().unwrap();
    recipes
        .into_iter()
        .map(|r| {
            let s = db::status(&r, &db::history(&c, &r.meta.slug)?, a.config.stale_days);
            Ok((r, s))
        })
        .collect()
}
fn search(a: &App, f: &Filter) -> anyhow::Result<Vec<(Recipe, String)>> {
    let recipes = db::search(&a.db.lock().unwrap(), f)?;
    let mut rows = listed(a, recipes)?;
    if f.sort == "verified" {
        rows.retain(|(_, s)| s == "Verified" || s == "Manually verified");
        let c = a.db.lock().unwrap();
        rows.sort_by_cached_key(|(r, _)| {
            std::cmp::Reverse(
                db::history(&c, &r.meta.slug)
                    .ok()
                    .and_then(|h| h.first().map(|v| v.checked_at.clone()))
                    .unwrap_or_default(),
            )
        });
    }
    Ok(rows)
}
async fn home(State(a): State<Shared>, Query(f): Query<Filter>, headers: HeaderMap) -> WebResult {
    if f.q.len() > 512 {
        return Ok((StatusCode::BAD_REQUEST, "Search is limited to 512 bytes.").into_response());
    }
    let rows = search(&a, &f)?;
    if headers.get("hx-request").is_some_and(|v| v == "true")
        && !headers.contains_key("hx-history-restore-request")
    {
        return Ok((
            [("vary", "HX-Request, HX-History-Restore-Request")],
            Html(render::results(&rows, &f)),
        )
            .into_response());
    }
    let all = db::search(&a.db.lock().unwrap(), &Filter::default())?;
    Ok((
        [("vary", "HX-Request, HX-History-Restore-Request")],
        Html(render::home(&a.config, &all, &rows, &f)),
    )
        .into_response())
}
async fn detail(State(a): State<Shared>, Path(slug): Path<String>) -> WebResult {
    let c = a.db.lock().unwrap();
    let Some(r) = db::get(&c, &slug)? else {
        return Ok(missing(&a.config));
    };
    let history = db::history(&c, &slug)?;
    let related = r
        .meta
        .related
        .iter()
        .filter_map(|s| db::get(&c, s).transpose())
        .collect::<anyhow::Result<Vec<_>>>()?;
    drop(c);
    Ok(Html(render::detail(
        &a.config,
        &r,
        &history,
        &listed(&a, related)?,
    ))
    .into_response())
}
async fn random(State(a): State<Shared>) -> WebResult {
    let c = a.db.lock().unwrap();
    use rusqlite::OptionalExtension;
    let slug = c
        .query_row(
            "SELECT slug FROM recipes ORDER BY random() LIMIT 1",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(anyhow::Error::from)?;
    Ok(match slug {
        Some(s) => (
            [("cache-control", "no-store")],
            Redirect::temporary(&format!("/trix/{s}")),
        )
            .into_response(),
        None => missing(&a.config),
    })
}
async fn api_search(State(a): State<Shared>, Query(f): Query<Filter>) -> WebResult {
    if f.q.len() > 512 {
        return Ok((StatusCode::BAD_REQUEST, "Query too long").into_response());
    }
    let rows = search(&a, &f)?;
    Ok(Json(serde_json::json!({"schema_version":1,"count":rows.len(),"tricks":rows.into_iter().map(|(r,s)|serde_json::json!({"recipe":r,"validation_status":s})).collect::<Vec<_>>()})).into_response())
}
async fn api_detail(State(a): State<Shared>, Path(slug): Path<String>) -> WebResult {
    let c = a.db.lock().unwrap();
    let Some(r) = db::get(&c, &slug)? else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error":"not_found"})),
        )
            .into_response());
    };
    let history = db::history(&c, &slug)?;
    Ok(Json(serde_json::json!({"schema_version":1,"validation_status":db::status(&r,&history,a.config.stale_days),"recipe":r,"validation_history":history})).into_response())
}
fn feed(a: &App, atom: bool) -> anyhow::Result<String> {
    let rows = db::search(
        &a.db.lock().unwrap(),
        &Filter {
            sort: "latest".into(),
            ..Default::default()
        },
    )?;
    let e = render::escape;
    let base = a.config.base_url.trim_end_matches('/');
    let updated = rows
        .first()
        .map(|r| format!("{}T00:00:00Z", r.meta.published))
        .unwrap_or("1970-01-01T00:00:00Z".into());
    let entries=rows.iter().take(30).map(|r|{let url=e(&format!("{base}/trix/{}",r.meta.slug));if atom {format!("<entry><id>{url}</id><title>{}</title><link href='{url}'/><updated>{}T00:00:00Z</updated><summary>{}</summary></entry>",e(&r.meta.title),r.meta.published,e(&r.meta.description))}else{let date=chrono::NaiveDate::parse_from_str(&r.meta.published,"%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().to_rfc2822();format!("<item><guid isPermaLink='true'>{url}</guid><link>{url}</link><title>{}</title><description>{}</description><pubDate>{date}</pubDate></item>",e(&r.meta.title),e(&r.meta.description))}}).collect::<String>();
    Ok(if atom {
        format!(
            "<?xml version='1.0' encoding='utf-8'?><feed xmlns='http://www.w3.org/2005/Atom'><id>{}</id><title>{}</title><link href='{}/atom.xml' rel='self'/><updated>{updated}</updated><author><name>{} editors</name></author>{entries}</feed>",
            e(base),
            e(&a.config.name),
            e(base),
            e(&a.config.name)
        )
    } else {
        format!(
            "<?xml version='1.0' encoding='utf-8'?><rss version='2.0'><channel><title>{}</title><link>{}</link><description>{}</description>{entries}</channel></rss>",
            e(&a.config.name),
            e(base),
            e(&a.config.description)
        )
    })
}
async fn rss(State(a): State<Shared>) -> WebResult {
    Ok((
        [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        feed(&a, false)?,
    )
        .into_response())
}
async fn atom(State(a): State<Shared>) -> WebResult {
    Ok((
        [(header::CONTENT_TYPE, "application/atom+xml; charset=utf-8")],
        feed(&a, true)?,
    )
        .into_response())
}
async fn submission_form(State(a): State<Shared>) -> Html<String> {
    Html(render::page(
        &a.config,
        "Suggest a source",
        "<section class='narrow prose'><p class='eyebrow'>LEAVE A TRAIL</p><h1>Know a good trick?</h1><p>Send a public source URL and a short description of the technique. An editor will review it. Submitting a link never publishes content or executes its code.</p><form method='post' action='/submit' class='submission'><label>Public source URL<input type='url' name='url' required maxlength='2048' placeholder='https://…'></label><label>What can you do with it?<input name='title' required maxlength='240' placeholder='The useful bit, in a sentence'></label><div class='honeypot' aria-hidden='true'><label>Leave empty<input name='website' tabindex='-1' autocomplete='off'></label></div><button type='submit'>Send for review →</button></form><p class='muted'>Please exclude private repositories, credentials and personal infrastructure details.</p></section>",
    ))
}
#[derive(Deserialize)]
struct Submission {
    url: String,
    title: String,
    #[serde(default)]
    website: String,
}
async fn submit(
    State(a): State<Shared>,
    headers: HeaderMap,
    Form(f): Form<Submission>,
) -> WebResult {
    if let Some(origin) = headers.get("origin")
        && origin.to_str().unwrap_or("") != a.config.base_url.trim_end_matches('/')
    {
        return Ok((StatusCode::FORBIDDEN, "Origin not allowed").into_response());
    }
    if !f.website.is_empty() {
        return Ok((StatusCode::BAD_REQUEST, "Invalid submission").into_response());
    }
    let mut rate = a.submissions.lock().unwrap();
    if rate.0.elapsed().as_secs() >= 60 {
        *rate = (std::time::Instant::now(), 0);
    }
    if rate.1 >= 20 {
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            [("retry-after", "60")],
            "Please try again later.",
        )
            .into_response());
    }
    rate.1 += 1;
    drop(rate);
    let result = db::submit(
        &a.db.lock().unwrap(),
        f.url.trim(),
        f.title.trim(),
        "community",
    );
    match result {Ok(_)=>Ok((StatusCode::ACCEPTED,Html(render::page(&a.config,"Source received","<section class='narrow prose'><p class='eyebrow'>IN THE NOTEBOOK</p><h1>Thanks for the lead.</h1><p>Your source is in the review queue. Duplicate URLs are kept as a single entry.</p><a href='/'>Back to the collection →</a></section>"))).into_response()),Err(_)=>Ok((StatusCode::BAD_REQUEST,"Use a public HTTP(S) URL and a title of 1–240 bytes. Credentials in URLs are not accepted.").into_response())}
}
async fn about(State(a): State<Shared>) -> Html<String> {
    Html(render::page(
        &a.config,
        "About & evidence",
        "<article class='narrow prose'><p class='eyebrow'>THE EDITORIAL CONTRACT</p><h1>Useful. Attributed. Checkable.</h1><p>nix-trix collects small techniques that solve real problems. It is a field guide, not a replacement for the manuals.</p><h2>Read the evidence</h2><ul><li><strong>Verified:</strong> a recorded automated runtime check passed, within its stated scope.</li><li><strong>Evaluation passed:</strong> Nix produced expected values; runtime behavior is unproven.</li><li><strong>Build passed:</strong> an artifact built; runtime behavior is unproven.</li><li><strong>Manually verified:</strong> a human supplied a dated environment and procedure.</li><li><strong>Untested:</strong> no runtime evidence; a syntax check alone stays here.</li><li><strong>Failed:</strong> the latest check failed.</li><li><strong>Stale:</strong> content changed or the evidence aged beyond the configured window.</li></ul><p>Source references support the technique. They do not imply their authors endorse this example. Configuration-inspired recipes are independently written, with private provenance retained by the editor.</p><h2 id='contribute'>Contribute a correction</h2><p>Each recipe is a directory containing README.md, metadata.toml, an example and optional tests. Submit an improved example with its source and validation procedure. Use the repository contribution link for corrections, or share a reference through the source suggestion page.</p><p><a href='/submit'>Suggest a source →</a> · <a href='/api/v1/trix'>Read-only JSON API →</a> · <a href='/atom.xml'>Atom feed →</a></p></article>",
    ))
}
async fn health(State(a): State<Shared>) -> WebResult {
    let count: i64 =
        a.db.lock()
            .unwrap()
            .query_row("SELECT count(*) FROM recipes", [], |r| r.get(0))
            .map_err(anyhow::Error::from)?;
    Ok(
        Json(
            serde_json::json!({"status":"ok","recipes":count,"version":env!("CARGO_PKG_VERSION")}),
        )
        .into_response(),
    )
}
async fn asset(Path(file): Path<String>) -> Response {
    if file == "wizard.png" {
        return (
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=86400"),
            ],
            include_bytes!("../static/wizard.png").as_slice(),
        )
            .into_response();
    }
    let (kind, body) = match file.as_str() {
        "style.css" => ("text/css", include_str!("../static/style.css")),
        "app.js" => ("text/javascript", include_str!("../static/app.js")),
        "htmx.min.js" => ("text/javascript", include_str!("../static/htmx.min.js")),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        body,
    )
        .into_response()
}
fn missing(c: &Config) -> Response {
    (StatusCode::NOT_FOUND,Html(render::page(c,"Not found","<section class='narrow prose'><p class='eyebrow'>404 / UNCHARTED TERRITORY</p><h1>No trick here.</h1><a href='/'>Back to the collection →</a></section>"))).into_response()
}
async fn not_found(State(a): State<Shared>) -> Response {
    missing(&a.config)
}
