use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, path::Path};

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub schema_version: u32,
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub problem: String,
    pub category: String,
    pub tags: Vec<String>,
    pub difficulty: String,
    pub platforms: Vec<String>,
    pub nix_compatibility: String,
    pub nixpkgs_compatibility: String,
    pub nixos_required: bool,
    pub flakes_required: bool,
    pub prerequisites: Vec<String>,
    pub source_urls: Vec<String>,
    pub source_authors: Vec<String>,
    pub origin: String,
    pub discovered: String,
    pub published: String,
    pub related: Vec<String>,
    pub validation_method: String,
    pub validation_plan: String,
    pub license: String,
    pub source_license: String,
    pub example: String,
    pub test: Option<String>,
    pub featured: bool,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Recipe {
    pub meta: Metadata,
    pub markdown: String,
    pub example: String,
    pub content_hash: String,
}
pub fn http_url(s: &str) -> bool {
    url::Url::parse(s).is_ok_and(|u| {
        matches!(u.scheme(), "https" | "http")
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none()
    })
}
pub fn slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn safe_file(dir: &Path, name: &str) -> Result<String> {
    ensure!(
        Path::new(name).components().count() == 1 && name != "." && name != "..",
        "file must be a plain filename"
    );
    let path = dir.join(name);
    let m = std::fs::symlink_metadata(&path)?;
    ensure!(
        m.is_file() && !m.file_type().is_symlink() && m.len() <= 262144,
        "unsafe or oversized recipe file"
    );
    Ok(std::fs::read_to_string(path)?)
}
pub fn load(root: &Path) -> Result<Vec<Recipe>> {
    let mut recipes = vec![];
    let mut ids = HashSet::new();
    for entry in std::fs::read_dir(root).context("read content directory")? {
        let entry = entry?;
        ensure!(
            !entry.file_type()?.is_symlink(),
            "symlink in content directory"
        );
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let dir = entry.path();
        let raw = safe_file(&dir, "metadata.toml")?;
        let m: Metadata =
            toml::from_str(&raw).with_context(|| format!("metadata in {}", dir.display()))?;
        ensure!(
            m.schema_version == 1 && slug(&m.slug) && slug(&m.id),
            "invalid recipe version or ID"
        );
        ensure!(
            entry.file_name().to_str() == Some(&m.slug),
            "slug differs from directory"
        );
        ensure!(ids.insert(m.id.clone()), "duplicate ID");
        ensure!(
            !m.title.is_empty() && !m.problem.is_empty() && !m.description.is_empty(),
            "empty editorial field"
        );
        ensure!(
            ["beginner", "intermediate", "advanced"].contains(&m.difficulty.as_str()),
            "invalid difficulty"
        );
        ensure!(
            ["manual", "parse", "eval", "build", "shell", "flake", "vm"]
                .contains(&m.validation_method.as_str()),
            "invalid validation method"
        );
        ensure!(
            !m.source_urls.is_empty() && m.source_urls.iter().all(|u| http_url(u)),
            "invalid attribution"
        );
        ensure!(
            !m.source_authors.is_empty() && !m.platforms.is_empty() && !m.license.is_empty(),
            "missing authors/platform/license"
        );
        for date in [&m.discovered, &m.published] {
            chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")?;
        }
        let markdown = safe_file(&dir, "README.md")?;
        let example = safe_file(&dir, &m.example)?;
        let test = m
            .test
            .as_ref()
            .map(|n| safe_file(&dir, n))
            .transpose()?
            .unwrap_or_default();
        let mut hash = Sha256::new();
        for data in [&raw, &markdown, &example, &test] {
            hash.update((data.len() as u64).to_be_bytes());
            hash.update(data.as_bytes());
        }
        recipes.push(Recipe {
            meta: m,
            markdown,
            example,
            content_hash: format!("{:x}", hash.finalize()),
        });
    }
    ensure!(!recipes.is_empty(), "empty catalogue");
    let slugs: HashSet<_> = recipes.iter().map(|r| r.meta.slug.as_str()).collect();
    for r in &recipes {
        ensure!(
            r.meta.related.iter().all(|s| slugs.contains(s.as_str())),
            "unknown related recipe"
        );
    }
    recipes.sort_by(|a, b| {
        b.meta
            .published
            .cmp(&a.meta.published)
            .then(a.meta.slug.cmp(&b.meta.slug))
    });
    Ok(recipes)
}
