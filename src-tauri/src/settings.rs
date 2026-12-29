//! User preferences. Unknown or missing values fall back to the default.

use crate::models::{Time, now};
use chrono::{DateTime, Days, Local, Months};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Retention {
    OneDay,
    OneWeek,
    OneMonth,
    OneYear,
    Forever,
}

impl Retention {
    /// Items older than this expire.
    pub fn limit(self) -> Option<Time> {
        let today = Local::now();
        let limit = match self {
            Retention::OneDay => today.checked_sub_days(Days::new(1)),
            Retention::OneWeek => today.checked_sub_days(Days::new(7)),
            Retention::OneMonth => today.checked_sub_months(Months::new(1)),
            Retention::OneYear => today.checked_sub_months(Months::new(12)),
            Retention::Forever => None,
        };
        limit.map(seconds)
    }
}

fn seconds(date: DateTime<Local>) -> Time {
    date.timestamp_micros() as f64 / 1e6
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    English,
    Spanish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Dark,
    Light,
}

/// `keys` is what the system registers, such as `shift+super+Semicolon`; `label` is what
/// people read, which depends on their keyboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    pub keys: String,
    pub label: String,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self { keys: "shift+super+Semicolon".into(), label: "⇧⌘Ñ".into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: Language,
    pub theme: Theme,
    pub shortcut: Shortcut,
    pub direct_paste: bool,
    pub plain_text: bool,
    pub sounds: bool,
    pub menu_bar_icon: bool,
    pub paused: bool,
    pub retention: Retention,
    /// Bundle ids of apps whose copies are not saved.
    pub excluded_apps: Vec<String>,
    pub backups: bool,
    pub backup_hours: u32,
    pub backup_days: u32,
    /// Last automatic backup, even if there was nothing new to save.
    pub last_backup_check: Option<Time>,
    /// Whether the app looks for new versions on its own.
    pub auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::System,
            shortcut: Shortcut::default(),
            direct_paste: true,
            plain_text: false,
            sounds: false,
            menu_bar_icon: true,
            paused: false,
            retention: Retention::OneMonth,
            excluded_apps: Vec::new(),
            backups: true,
            backup_hours: 3,
            backup_days: 15,
            last_backup_check: None,
            auto_update: true,
        }
    }
}

impl Settings {
    pub fn is_backup_due(&self) -> bool {
        let wait = f64::from(self.backup_hours) * 3600.0;
        // A clock set back must not stop the backups.
        self.backups && self.last_backup_check.is_none_or(|last| !(0.0..wait).contains(&(now() - last)))
    }

    /// Backups older than this are deleted.
    pub fn backup_limit(&self) -> Time {
        Local::now().checked_sub_days(Days::new(self.backup_days.max(1).into())).map_or(0.0, seconds)
    }
}
