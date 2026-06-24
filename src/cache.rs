// SPDX-License-Identifier: MPL-2.0

use anyhow::{Context, Result};
use std::path::PathBuf;

use crate::api::Member;

fn cache_path() -> Result<PathBuf> {
    let base = dirs::data_local_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
        .context("could not determine data directory")?;
    Ok(base.join("oireachtas-votes").join("members.json"))
}

pub fn exists() -> Result<bool> {
    Ok(cache_path()?.exists())
}

pub fn save(members: &[Member]) -> Result<()> {
    let path = cache_path()?;
    std::fs::create_dir_all(path.parent().unwrap())?;
    let json = serde_json::to_string(members)?;
    std::fs::write(&path, json).context("writing member cache")?;
    eprintln!("  Cache saved to {}", path.display());
    Ok(())
}

pub fn load() -> Result<Vec<Member>> {
    let path = cache_path()?;
    eprintln!("  Loading from cache: {}", path.display());
    let json = std::fs::read_to_string(&path).context("reading member cache")?;
    serde_json::from_str(&json).context("parsing member cache")
}
