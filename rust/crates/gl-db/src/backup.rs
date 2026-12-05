//! Backup com `VACUUM INTO`: uma cópia consistente mesmo com o app gravando.

use std::path::{Path, PathBuf};

use crate::{Db, Result};

const PREFIX: &str = "geoleads-";
const SUFFIX: &str = ".db";

impl Db {
    /// Grava `geoleads-{rótulo}.db` na pasta e mantém só as `keep` cópias mais novas.
    /// O rótulo costuma ser a data ("2026-12-03"); repetir o rótulo substitui a cópia do dia.
    pub fn backup(&self, dir: impl AsRef<Path>, label: &str, keep: usize) -> Result<PathBuf> {
        let dir = dir.as_ref();
        std::fs::create_dir_all(dir)?;
        let label: String = label
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let target = dir.join(format!("{PREFIX}{label}{SUFFIX}"));
        if target.exists() {
            std::fs::remove_file(&target)?;
        }
        self.conn
            .execute("VACUUM INTO ?1", [target.to_string_lossy().as_ref()])?;

        let mut copies: Vec<PathBuf> = std::fs::read_dir(dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(SUFFIX))
            })
            .collect();
        // Rótulos de data em ISO ordenam pelo nome.
        copies.sort();
        let excess = copies.len().saturating_sub(keep.max(1));
        for old in copies.into_iter().take(excess) {
            std::fs::remove_file(old)?;
        }
        Ok(target)
    }
}
