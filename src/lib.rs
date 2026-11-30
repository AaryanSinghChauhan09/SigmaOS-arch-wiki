// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS arch-wiki - Arch wiki documentation management.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPage {
    pub title: String,
    pub content: String,
    pub category: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiManager {
    pub pages: BTreeMap<String, WikiPage>,
}

impl WikiManager {
    pub fn new() -> Self {
        Self {
            pages: BTreeMap::new(),
        }
    }

    pub fn add_page(&mut self, page: WikiPage) {
        self.pages.insert(page.title.clone(), page);
    }

    pub fn get_page(&self, title: &str) -> Option<&WikiPage> {
        self.pages.get(title)
    }

    pub fn list_by_category(&self, category: &str) -> Vec<&WikiPage> {
        self.pages
            .values()
            .filter(|p| p.category == category)
            .collect()
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_ARCH_WIKI_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/arch-wiki.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }
}

impl Default for WikiManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_manager() {
        let manager = WikiManager::new();
        assert_eq!(manager.pages.len(), 0);
    }

    #[test]
    fn test_add_page() {
        let mut manager = WikiManager::new();
        let page = WikiPage {
            title: "Test".to_string(),
            content: "Test content".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        manager.add_page(page);
        assert_eq!(manager.pages.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut manager = WikiManager::new();
        let page = WikiPage {
            title: "Test".to_string(),
            content: "Test content".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        manager.add_page(page);
        let path = PathBuf::from("/tmp/test-arch-wiki.json");
        manager.save_to(&path).unwrap();
        let manager2 = WikiManager::load_from(&path).unwrap();
        assert_eq!(manager2.pages.len(), 1);
        std::fs::remove_file(path).ok();
    }
}
