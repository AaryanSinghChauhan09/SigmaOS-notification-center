//! SigmaOS notification center.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum NotificationError { InvalidNotification(String), }
impl fmt::Display for NotificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidNotification(e) => write!(f, "invalid notification: {e}"), }
    }
}
impl std::error::Error for NotificationError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Notification { pub id: String, pub app: String, pub title: String, pub body: String }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NotificationCenterConfig { pub max_notifications: u32, pub notifications: BTreeMap<String, Notification> }

impl NotificationCenterConfig {
    pub fn new() -> Self { Self { max_notifications: 100, notifications: BTreeMap::new() } }
    pub fn add_notification(&mut self, notification: Notification) -> Result<(), NotificationError> {
        if notification.title.is_empty() { return Err(NotificationError::InvalidNotification("title empty".into())); }
        self.notifications.insert(notification.id.clone(), notification);
        Ok(())
    }
    pub fn list_notifications(&self) -> Vec<&Notification> { self.notifications.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_notification() { let mut cfg = NotificationCenterConfig::new(); cfg.add_notification(Notification { id: "1".to_string(), app: "System".to_string(), title: "Test".to_string(), body: "Test body".to_string() }).unwrap(); assert_eq!(cfg.list_notifications().len(), 1); } }
