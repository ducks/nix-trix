use crate::catalogue::Recipe;
use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Default, Clone, Deserialize)]
pub struct Filter {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub sort: String,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Validation {
    pub status: String,
    pub method: String,
    pub checked_at: String,
    pub content_hash: String,
    pub environment: String,
    pub summary: String,
}
pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;
CREATE TABLE IF NOT EXISTS recipes(slug TEXT PRIMARY KEY, data TEXT NOT NULL);
CREATE VIRTUAL TABLE IF NOT EXISTS recipe_fts USING fts5(slug UNINDEXED,title,description,body,tags,tokenize='unicode61');
CREATE TABLE IF NOT EXISTS validations(id INTEGER PRIMARY KEY,slug TEXT NOT NULL,data TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS candidates(id INTEGER PRIMARY KEY,url TEXT UNIQUE NOT NULL,title TEXT NOT NULL,source TEXT NOT NULL,status TEXT NOT NULL DEFAULT 'pending',created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE IF NOT EXISTS checkpoints(source TEXT PRIMARY KEY,etag TEXT,modified TEXT,checked TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS source_events(id INTEGER PRIMARY KEY,source TEXT NOT NULL,status TEXT NOT NULL,detail TEXT NOT NULL,created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);")?;
    Ok(conn)
}
pub fn reindex(c: &mut Connection, recipes: &[Recipe]) -> Result<()> {
    let tx = c.transaction()?;
    tx.execute("DELETE FROM recipes", [])?;
    tx.execute("DELETE FROM recipe_fts", [])?;
    for r in recipes {
        tx.execute(
            "INSERT INTO recipes VALUES (?1,?2)",
            params![r.meta.slug, serde_json::to_string(r)?],
        )?;
        tx.execute(
            "INSERT INTO recipe_fts VALUES (?1,?2,?3,?4,?5)",
            params![
                r.meta.slug,
                r.meta.title,
                r.meta.description,
                format!("{} {}", r.markdown, r.meta.problem),
                r.meta.tags.join(" ")
            ],
        )?;
    }
    tx.commit()?;
    Ok(())
}
pub fn search(c: &Connection, f: &Filter) -> Result<Vec<Recipe>> {
    ensure!(f.q.len() <= 512, "query too long");
    let query =
        f.q.split_whitespace()
            .map(|s| format!("\"{}\"", s.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");
    let (sql, arg) = if query.is_empty() {
        ("SELECT data FROM recipes ORDER BY slug", None)
    } else {
        (
            "SELECT data FROM recipes JOIN recipe_fts ON recipes.slug=recipe_fts.slug WHERE recipe_fts MATCH ?1 ORDER BY bm25(recipe_fts,0,5,3,1,2)",
            Some(query),
        )
    };
    let mut stmt = c.prepare(sql)?;
    let mut rows = if let Some(q) = arg {
        stmt.query([q])?
    } else {
        stmt.query([])?
    };
    let mut out = vec![];
    while let Some(row) = rows.next()? {
        let r: Recipe = serde_json::from_str(&row.get::<_, String>(0)?)?;
        let m = &r.meta;
        if (!f.category.is_empty() && m.category != f.category)
            || (!f.tag.is_empty() && !m.tags.contains(&f.tag))
            || (!f.difficulty.is_empty() && m.difficulty != f.difficulty)
            || (!f.platform.is_empty() && !m.platforms.contains(&f.platform))
        {
            continue;
        }
        out.push(r);
    }
    if f.sort == "latest" || f.q.is_empty() {
        out.sort_by(|a, b| {
            b.meta
                .published
                .cmp(&a.meta.published)
                .then(a.meta.slug.cmp(&b.meta.slug))
        });
    }
    if f.sort == "featured" {
        out.retain(|r| r.meta.featured);
    }
    Ok(out)
}
pub fn get(c: &Connection, slug: &str) -> Result<Option<Recipe>> {
    use rusqlite::OptionalExtension;
    c.query_row("SELECT data FROM recipes WHERE slug=?1", [slug], |row| {
        row.get::<_, String>(0)
    })
    .optional()?
    .map(|s| serde_json::from_str(&s).map_err(Into::into))
    .transpose()
}
pub fn history(c: &Connection, slug: &str) -> Result<Vec<Validation>> {
    let mut s =
        c.prepare("SELECT data FROM validations WHERE slug=?1 ORDER BY id DESC LIMIT 50")?;
    let rows = s.query_map([slug], |row| row.get::<_, String>(0))?;
    rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
}
pub fn status(r: &Recipe, history: &[Validation], stale_days: i64) -> String {
    let Some(v) = history.first() else {
        return "Untested".into();
    };
    if v.content_hash != r.content_hash
        || chrono::DateTime::parse_from_rfc3339(&v.checked_at).map_or(true, |t| {
            chrono::Utc::now().signed_duration_since(t).num_days() >= stale_days
        })
    {
        return "Stale".into();
    }
    v.status.clone()
}
pub fn record(c: &Connection, slug: &str, v: &Validation) -> Result<()> {
    ensure!(
        [
            "Verified",
            "Evaluation passed",
            "Build passed",
            "Manually verified",
            "Untested",
            "Failed"
        ]
        .contains(&v.status.as_str()),
        "unknown validation state"
    );
    ensure!(get(c, slug)?.is_some(), "unknown recipe");
    chrono::DateTime::parse_from_rfc3339(&v.checked_at)?;
    c.execute(
        "INSERT INTO validations(slug,data) VALUES (?1,?2)",
        params![slug, serde_json::to_string(v)?],
    )?;
    Ok(())
}
pub fn submit(c: &Connection, url: &str, title: &str, source: &str) -> Result<bool> {
    ensure!(
        crate::catalogue::http_url(url)
            && url.len() <= 2048
            && !title.is_empty()
            && title.len() <= 240,
        "invalid URL or title"
    );
    let mut u = url::Url::parse(url)?;
    u.set_fragment(None);
    Ok(c.execute(
        "INSERT OR IGNORE INTO candidates(url,title,source) VALUES (?1,?2,?3)",
        params![u.as_str(), title, source],
    )? > 0)
}
