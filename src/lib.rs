// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS notification center - notification management with priorities and actions.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Normal,
    High,
    Urgent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationError {
    EmptyTitle,
    EmptyId,
    EmptyApp,
    InvalidPriority(String),
    NotFound(String),
    Duplicate(String),
}

impl fmt::Display for NotificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTitle => write!(f, "notification title must not be empty"),
            Self::EmptyId => write!(f, "notification id must not be empty"),
            Self::EmptyApp => write!(f, "notification app must not be empty"),
            Self::InvalidPriority(p) => write!(f, "invalid priority: {p}"),
            Self::NotFound(id) => write!(f, "notification not found: {id}"),
            Self::Duplicate(id) => write!(f, "duplicate notification id: {id}"),
        }
    }
}

impl std::error::Error for NotificationError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationAction {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: String,
    pub app: String,
    pub title: String,
    pub body: String,
    pub priority: Priority,
    pub timestamp: u64,
    pub dismissed: bool,
    pub acknowledged: bool,
    pub category: Option<String>,
    pub actions: Vec<NotificationAction>,
}

impl Notification {
    pub fn new(
        id: impl Into<String>,
        app: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
    ) -> Result<Self, NotificationError> {
        let id = id.into();
        let app = app.into();
        let title = title.into();
        if id.is_empty() {
            return Err(NotificationError::EmptyId);
        }
        if app.is_empty() {
            return Err(NotificationError::EmptyApp);
        }
        if title.is_empty() {
            return Err(NotificationError::EmptyTitle);
        }
        Ok(Self {
            id,
            app,
            title,
            body: body.into(),
            priority: Priority::Normal,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            dismissed: false,
            acknowledged: false,
            category: None,
            actions: vec![],
        })
    }

    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn with_action(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.actions.push(NotificationAction {
            id: id.into(),
            label: label.into(),
        });
        self
    }

    pub fn dismiss(&mut self) {
        self.dismissed = true;
    }

    pub fn acknowledge(&mut self) {
        self.acknowledged = true;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationCenterConfig {
    pub max_notifications: usize,
    pub notifications: BTreeMap<String, Notification>,
    pub do_not_disturb: bool,
}

impl NotificationCenterConfig {
    pub fn new() -> Self {
        Self {
            max_notifications: 100,
            notifications: BTreeMap::new(),
            do_not_disturb: false,
        }
    }

    pub fn add_notification(
        &mut self,
        notification: Notification,
    ) -> Result<(), NotificationError> {
        if self.notifications.contains_key(&notification.id) {
            return Err(NotificationError::Duplicate(notification.id));
        }
        if self.notifications.len() >= self.max_notifications {
            let oldest = self
                .notifications
                .keys()
                .next()
                .cloned()
                .expect("should have oldest");
            self.notifications.remove(&oldest);
        }
        self.notifications
            .insert(notification.id.clone(), notification);
        Ok(())
    }

    pub fn remove_notification(&mut self, id: &str) -> Result<Notification, NotificationError> {
        self.notifications
            .remove(id)
            .ok_or_else(|| NotificationError::NotFound(id.to_string()))
    }

    pub fn get_notification(&self, id: &str) -> Result<&Notification, NotificationError> {
        self.notifications
            .get(id)
            .ok_or_else(|| NotificationError::NotFound(id.to_string()))
    }

    pub fn dismiss_notification(&mut self, id: &str) -> Result<(), NotificationError> {
        if let Some(n) = self.notifications.get_mut(id) {
            n.dismiss();
            Ok(())
        } else {
            Err(NotificationError::NotFound(id.to_string()))
        }
    }

    pub fn acknowledge_notification(&mut self, id: &str) -> Result<(), NotificationError> {
        if let Some(n) = self.notifications.get_mut(id) {
            n.acknowledge();
            Ok(())
        } else {
            Err(NotificationError::NotFound(id.to_string()))
        }
    }

    pub fn list_notifications(&self) -> Vec<&Notification> {
        self.notifications.values().collect()
    }

    pub fn list_by_priority(&self, priority: Priority) -> Vec<&Notification> {
        self.notifications
            .values()
            .filter(|n| n.priority == priority)
            .collect()
    }

    pub fn list_by_app(&self, app: &str) -> Vec<&Notification> {
        self.notifications
            .values()
            .filter(|n| n.app == app)
            .collect()
    }

    pub fn list_undismissed(&self) -> Vec<&Notification> {
        self.notifications
            .values()
            .filter(|n| !n.dismissed)
            .collect()
    }

    pub fn clear_dismissed(&mut self) {
        self.notifications.retain(|_, n| !n.dismissed);
    }

    pub fn clear_all(&mut self) {
        self.notifications.clear();
    }

    pub fn toggle_dnd(&mut self) -> bool {
        self.do_not_disturb = !self.do_not_disturb;
        self.do_not_disturb
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_NOTIFICATION_CENTER_FILE") {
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
        base.join("sigmaos/notification-center.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // notification configuration must not be world-writable state.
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

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for NotificationCenterConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_notification() {
        let notif = Notification::new("1", "System", "Test", "Test body").unwrap();
        assert_eq!(notif.id, "1");
        assert_eq!(notif.app, "System");
        assert_eq!(notif.title, "Test");
        assert_eq!(notif.priority, Priority::Normal);
        assert!(!notif.dismissed);
    }

    #[test]
    fn test_notification_validation() {
        assert!(Notification::new("", "app", "title", "body").is_err());
        assert!(Notification::new("id", "", "title", "body").is_err());
        assert!(Notification::new("id", "app", "", "body").is_err());
    }

    #[test]
    fn test_add_notification() {
        let mut cfg = NotificationCenterConfig::new();
        let notif = Notification::new("1", "System", "Test", "Test body")
            .unwrap()
            .with_priority(Priority::High);
        cfg.add_notification(notif).unwrap();
        assert_eq!(cfg.list_notifications().len(), 1);
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut cfg = NotificationCenterConfig::new();
        let notif = Notification::new("1", "System", "Test", "Test body").unwrap();
        cfg.add_notification(notif.clone()).unwrap();
        assert!(cfg.add_notification(notif).is_err());
    }

    #[test]
    fn test_dismiss_notification() {
        let mut cfg = NotificationCenterConfig::new();
        let notif = Notification::new("1", "System", "Test", "Test body").unwrap();
        cfg.add_notification(notif).unwrap();
        cfg.dismiss_notification("1").unwrap();
        assert!(cfg.get_notification("1").unwrap().dismissed);
    }

    #[test]
    fn test_clear_dismissed() {
        let mut cfg = NotificationCenterConfig::new();
        cfg.add_notification(Notification::new("1", "System", "Test", "Test body").unwrap())
            .unwrap();
        cfg.dismiss_notification("1").unwrap();
        cfg.clear_dismissed();
        assert_eq!(cfg.list_notifications().len(), 0);
    }

    #[test]
    fn test_list_by_priority() {
        let mut cfg = NotificationCenterConfig::new();
        cfg.add_notification(
            Notification::new("1", "System", "Test", "Test body")
                .unwrap()
                .with_priority(Priority::High),
        )
        .unwrap();
        cfg.add_notification(
            Notification::new("2", "System", "Test2", "Test body2")
                .unwrap()
                .with_priority(Priority::Low),
        )
        .unwrap();
        assert_eq!(cfg.list_by_priority(Priority::High).len(), 1);
        assert_eq!(cfg.list_by_priority(Priority::Low).len(), 1);
    }

    #[test]
    fn test_toggle_dnd() {
        let mut cfg = NotificationCenterConfig::new();
        assert!(!cfg.do_not_disturb);
        assert!(cfg.toggle_dnd());
        assert!(cfg.do_not_disturb);
    }

    #[test]
    fn test_persistence() {
        let mut cfg = NotificationCenterConfig::new();
        cfg.add_notification(Notification::new("1", "System", "Test", "Test body").unwrap())
            .unwrap();
        let path = PathBuf::from("/tmp/test-notification-center.json");
        cfg.save_to(&path).unwrap();
        let cfg2 = NotificationCenterConfig::load_from(&path).unwrap();
        assert_eq!(cfg2.list_notifications().len(), 1);
        std::fs::remove_file(path).ok();
    }
}
