//! Content-addressed asset library for craft projects.
//!
//! Assets are deduplicated by a caller-supplied content hash (e.g. a
//! BLAKE3/SHA-256 hex digest computed by the caller — this crate stays
//! std-only and does not hash file contents itself). The library indexes
//! assets by id, kind, and tags for lookup by craft applications.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Broad media classification for an asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
    Image,
    Audio,
    Video,
    Font,
    Model3d,
    Document,
    Data,
    Other,
}

impl AssetKind {
    /// Parse a kind name (`image`, `audio`, `font`, ...).
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "image" | "img" | "png" | "jpg" | "svg" => Some(Self::Image),
            "audio" | "sound" | "mp3" | "wav" => Some(Self::Audio),
            "video" | "mp4" | "mov" => Some(Self::Video),
            "font" | "ttf" | "otf" => Some(Self::Font),
            "model" | "model3d" | "obj" | "gltf" | "3d" => Some(Self::Model3d),
            "document" | "doc" | "pdf" => Some(Self::Document),
            "data" | "json" | "csv" => Some(Self::Data),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

/// A registered asset reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    /// Stable caller-chosen identifier (unique within the library).
    pub id: String,
    /// Content hash deduplicating identical payloads.
    pub hash: String,
    pub kind: AssetKind,
    /// Path or URI where the payload lives, relative to a project root.
    pub path: String,
    /// Human-readable tags for faceted lookup.
    pub tags: Vec<String>,
    /// Payload size in bytes, if known.
    pub byte_len: u64,
}

/// Errors produced by [`AssetLibrary`] operations.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AssetError {
    #[error("invalid asset id: {0}")]
    InvalidId(String),
    #[error("duplicate asset id: {0}")]
    DuplicateId(String),
    #[error("asset not found: {0}")]
    NotFound(String),
    #[error("empty content hash")]
    EmptyHash,
}

/// Library of assets with id/kind/tag indexing and hash dedupe.
///
/// Persisted as JSON via [`AssetLibrary::save`]/[`AssetLibrary::load`];
/// callers choose the path (convention: `$XDG_STATE_HOME/sigmaos/`).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AssetLibrary {
    by_id: BTreeMap<String, Asset>,
    #[serde(default)]
    by_hash: BTreeMap<String, Vec<String>>,
}

impl AssetLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an asset. Fails on empty id/hash or duplicate id.
    /// Identical content hashes are allowed — they alias the same
    /// payload under different ids (dedupe is informational via
    /// [`Self::duplicates`]).
    pub fn register(&mut self, asset: Asset) -> Result<(), AssetError> {
        if asset.id.trim().is_empty() {
            return Err(AssetError::InvalidId(asset.id));
        }
        if asset.hash.trim().is_empty() {
            return Err(AssetError::EmptyHash);
        }
        if self.by_id.contains_key(&asset.id) {
            return Err(AssetError::DuplicateId(asset.id));
        }
        self.by_hash
            .entry(asset.hash.clone())
            .or_default()
            .push(asset.id.clone());
        self.by_id.insert(asset.id.clone(), asset);
        Ok(())
    }

    /// Fetch an asset by id.
    pub fn get(&self, id: &str) -> Option<&Asset> {
        self.by_id.get(id)
    }

    /// Remove an asset by id.
    pub fn remove(&mut self, id: &str) -> Result<Asset, AssetError> {
        let asset = self
            .by_id
            .remove(id)
            .ok_or_else(|| AssetError::NotFound(id.to_string()))?;
        if let Some(ids) = self.by_hash.get_mut(&asset.hash) {
            ids.retain(|i| i != id);
            if ids.is_empty() {
                self.by_hash.remove(&asset.hash);
            }
        }
        Ok(asset)
    }

    /// All ids sharing a content hash (including `id` itself).
    pub fn duplicates(&self, hash: &str) -> Vec<&str> {
        self.by_hash
            .get(hash)
            .map(|v| v.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// Assets of a given kind.
    pub fn by_kind(&self, kind: AssetKind) -> Vec<&Asset> {
        self.by_id.values().filter(|a| a.kind == kind).collect()
    }

    /// Assets carrying a given tag.
    pub fn by_tag(&self, tag: &str) -> Vec<&Asset> {
        self.by_id
            .values()
            .filter(|a| a.tags.iter().any(|t| t == tag))
            .collect()
    }

    /// Total registered assets.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// All assets in id order.
    pub fn all(&self) -> impl Iterator<Item = &Asset> {
        self.by_id.values()
    }

    /// Write the library as JSON, creating parent dirs. Atomic via
    /// write-to-temp + rename.
    pub fn save(&self, path: &std::path::Path) -> Result<(), AssetError> {
        use std::io::Write;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|_| AssetError::NotFound(dir.display().to_string()))?;
        }
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_string_pretty(self)
            .map_err(|_| AssetError::InvalidId("serialize".into()))?;
        let mut f = std::fs::File::create(&tmp)
            .map_err(|_| AssetError::NotFound(tmp.display().to_string()))?;
        f.write_all(data.as_bytes())
            .and_then(|_| f.sync_all())
            .map_err(|_| AssetError::NotFound(tmp.display().to_string()))?;
        std::fs::rename(&tmp, path)
            .map_err(|_| AssetError::NotFound(path.display().to_string()))?;
        Ok(())
    }

    /// Load a library from JSON; missing file yields an empty library.
    pub fn load(path: &std::path::Path) -> Result<Self, AssetError> {
        match std::fs::read_to_string(path) {
            Ok(s) => serde_json::from_str(&s)
                .map_err(|_| AssetError::InvalidId("corrupt library file".into())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::new()),
            Err(_) => Err(AssetError::NotFound(path.display().to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: &str, hash: &str) -> Asset {
        Asset {
            id: id.into(),
            hash: hash.into(),
            kind: AssetKind::Image,
            path: format!("assets/{id}.png"),
            tags: vec!["texture".into()],
            byte_len: 1024,
        }
    }

    #[test]
    fn register_and_get_aaa() {
        // Arrange
        let mut lib = AssetLibrary::new();
        // Act
        lib.register(asset("logo", "h1")).unwrap();
        // Assert
        assert_eq!(lib.get("logo").unwrap().path, "assets/logo.png");
        assert_eq!(lib.len(), 1);
    }

    #[test]
    fn duplicate_id_rejected_aaa() {
        // Arrange
        let mut lib = AssetLibrary::new();
        lib.register(asset("a", "h1")).unwrap();
        // Act
        let res = lib.register(asset("a", "h2"));
        // Assert
        assert_eq!(res, Err(AssetError::DuplicateId("a".into())));
    }

    #[test]
    fn empty_hash_rejected_aaa() {
        // Arrange
        let mut lib = AssetLibrary::new();
        let mut a = asset("x", "");
        a.hash = "  ".into();
        // Act
        let res = lib.register(a);
        // Assert
        assert_eq!(res, Err(AssetError::EmptyHash));
    }

    #[test]
    fn hash_dedupe_reports_aliases_aaa() {
        // Arrange
        let mut lib = AssetLibrary::new();
        lib.register(asset("a", "same")).unwrap();
        lib.register(asset("b", "same")).unwrap();
        lib.register(asset("c", "other")).unwrap();
        // Act
        let dups = lib.duplicates("same");
        // Assert
        assert_eq!(dups, vec!["a", "b"]);
    }

    #[test]
    fn kind_and_tag_queries_aaa() {
        // Arrange
        let mut lib = AssetLibrary::new();
        let mut snd = asset("theme", "h9");
        snd.kind = AssetKind::Audio;
        snd.tags = vec!["ui".into()];
        lib.register(asset("logo", "h1")).unwrap();
        lib.register(snd).unwrap();
        // Act + Assert
        assert_eq!(lib.by_kind(AssetKind::Audio).len(), 1);
        assert_eq!(lib.by_tag("ui").len(), 1);
        assert_eq!(lib.by_tag("texture").len(), 1);
    }

    #[test]
    fn remove_cleans_hash_index_aaa() {
        // Arrange
        let mut lib = AssetLibrary::new();
        lib.register(asset("a", "h1")).unwrap();
        lib.register(asset("b", "h1")).unwrap();
        // Act
        lib.remove("a").unwrap();
        // Assert
        assert_eq!(lib.duplicates("h1"), vec!["b"]);
        assert_eq!(lib.remove("zzz"), Err(AssetError::NotFound("zzz".into())));
    }

    #[test]
    fn kind_parse_roundtrip_aaa() {
        // Arrange + Act + Assert
        assert_eq!(AssetKind::parse("font"), Some(AssetKind::Font));
        assert_eq!(AssetKind::parse("MODEL3D"), Some(AssetKind::Model3d));
        assert_eq!(AssetKind::parse("bogus"), None);
    }
}
