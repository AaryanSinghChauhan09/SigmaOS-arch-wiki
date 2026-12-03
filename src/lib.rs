// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS wiki-client - SigmaOS wiki documentation management.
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
        base.join("sigmaos/wiki-client.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // wiki state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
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
    fn test_get_page() {
        let mut manager = WikiManager::new();
        let page = WikiPage {
            title: "Test".to_string(),
            content: "Test content".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        manager.add_page(page);
        assert!(manager.get_page("Test").is_some());
        assert!(manager.get_page("Nonexistent").is_none());
    }

    #[test]
    fn test_list_by_category() {
        let mut manager = WikiManager::new();
        let page1 = WikiPage {
            title: "Page1".to_string(),
            content: "Content1".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        let page2 = WikiPage {
            title: "Page2".to_string(),
            content: "Content2".to_string(),
            category: "Technical".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        let page3 = WikiPage {
            title: "Page3".to_string(),
            content: "Content3".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        manager.add_page(page1);
        manager.add_page(page2);
        manager.add_page(page3);

        let general_pages = manager.list_by_category("General");
        assert_eq!(general_pages.len(), 2);

        let technical_pages = manager.list_by_category("Technical");
        assert_eq!(technical_pages.len(), 1);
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
        let path = PathBuf::from("/tmp/test-wiki-client.json");
        manager.save_to(&path).unwrap();
        let manager2 = WikiManager::load_from(&path).unwrap();
        assert_eq!(manager2.pages.len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_load_nonexistent_file() {
        let path = PathBuf::from("/tmp/nonexistent-wiki-client.json");
        let manager = WikiManager::load_from(&path).unwrap();
        assert_eq!(manager.pages.len(), 0);
    }

    #[test]
    fn test_save_creates_directories() {
        let mut manager = WikiManager::new();
        let page = WikiPage {
            title: "Test".to_string(),
            content: "Test content".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        manager.add_page(page);
        let path = PathBuf::from("/tmp/nested/dir/wiki-client.json");
        manager.save_to(&path).unwrap();
        assert!(path.exists());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_duplicate_page_overwrites() {
        let mut manager = WikiManager::new();
        let page1 = WikiPage {
            title: "Test".to_string(),
            content: "Content1".to_string(),
            category: "General".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        let page2 = WikiPage {
            title: "Test".to_string(),
            content: "Content2".to_string(),
            category: "Technical".to_string(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        };
        manager.add_page(page1);
        manager.add_page(page2);
        assert_eq!(manager.pages.len(), 1);
        assert_eq!(manager.get_page("Test").unwrap().content, "Content2");
    }
}
