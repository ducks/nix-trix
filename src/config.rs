use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub base_url: String,
    pub bind: String,
    pub database: String,
    pub content: String,
    pub project_url: String,
    pub repository_url: String,
    pub stale_days: i64,
}
impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let c: Self = toml::from_str(&std::fs::read_to_string(path).context("read site config")?)?;
        for u in [&c.base_url, &c.project_url] {
            ensure!(crate::catalogue::http_url(u), "invalid configured URL");
        }
        ensure!(
            c.repository_url.is_empty() || crate::catalogue::http_url(&c.repository_url),
            "invalid repository URL"
        );
        ensure!(c.stale_days > 0, "stale_days must be positive");
        Ok(c)
    }
}
