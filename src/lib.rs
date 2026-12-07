#![forbid(unsafe_code)]
//! Craft shared asset-library, color-math, and geometry utilities for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CraftLibError {
    #[error("asset not found: {0}")]
    NotFound(String),
    #[error("duplicate asset id: {0}")]
    AlreadyExists(String),
    #[error("invalid asset id: {0}")]
    InvalidId(String),
}

pub type ComponentError = CraftLibError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryStatus {
    Ready,
    Running,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentEntry {
    pub id: String,
    pub label: String,
    pub status: EntryStatus,
    pub tags: Vec<String>,
}

impl ComponentEntry {
    pub fn new(id: &str, label: &str) -> Result<Self, CraftLibError> {
        if id.trim().is_empty() {
            return Err(CraftLibError::InvalidId(id.to_string()));
        }
        Ok(Self {
            id: id.to_string(),
            label: label.to_string(),
            status: EntryStatus::Ready,
            tags: Vec::new(),
        })
    }

    pub fn add_tag(&mut self, tag: &str) {
        self.tags.push(tag.to_string());
    }
}

#[derive(Debug, Default)]
pub struct ComponentRegistry {
    entries: Vec<ComponentEntry>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, entry: ComponentEntry) -> Result<(), CraftLibError> {
        if entry.id.trim().is_empty() {
            return Err(CraftLibError::InvalidId(entry.id));
        }
        if self.entries.iter().any(|e| e.id == entry.id) {
            return Err(CraftLibError::AlreadyExists(entry.id));
        }
        self.entries.push(entry);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<&ComponentEntry, CraftLibError> {
        self.entries
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| CraftLibError::NotFound(id.to_string()))
    }

    pub fn list(&self) -> &[ComponentEntry] {
        &self.entries
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }
}

/// Linearly interpolates between two values.
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_craftlibs_registry_and_lerp_aaa() {
        // Arrange
        let mut reg = ComponentRegistry::new();
        let mut entry = ComponentEntry::new("palette", "Shared Palette").unwrap();
        entry.add_tag("color");
        reg.register(entry).unwrap();

        // Act
        let found = reg.get("palette").unwrap();
        let mid = lerp(10.0, 20.0, 0.5);

        // Assert
        assert_eq!(reg.count(), 1);
        assert_eq!(found.tags, vec!["color"]);
        assert!((mid - 15.0).abs() < 1e-6);
    }

    #[test]
    fn test_duplicate_asset_fails_fast_aaa() {
        // Arrange
        let mut reg = ComponentRegistry::new();
        let item = ComponentEntry::new("dup", "Dup").unwrap();
        reg.register(item.clone()).unwrap();

        // Act
        let res = reg.register(item);

        // Assert
        assert!(matches!(res, Err(CraftLibError::AlreadyExists(_))));
    }
}
