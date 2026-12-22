//! Items as the interface shows them: light, with long texts cut.

use crate::models::{Item, Kind, Time};
use serde::Serialize;

/// Enough to fill a card. The whole text never leaves Rust.
const TEXT_LIMIT: usize = 1200;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub kind: Kind,
    pub title: Option<String>,
    pub text: String,
    pub characters: usize,
    pub files: Vec<String>,
    /// Address of the image in the `media` protocol.
    pub image: Option<String>,
    pub app_name: Option<String>,
    pub app_id: Option<String>,
    pub created_at: Time,
    pub favorite: bool,
    pub pinned: bool,
    pub pinboard: Option<String>,
}

impl Card {
    pub fn new(item: &Item) -> Self {
        let text = item.text.as_deref().unwrap_or(&item.preview);
        Self {
            id: item.id.clone(),
            kind: item.kind,
            title: item.custom_title.clone(),
            text: text.chars().take(TEXT_LIMIT).collect(),
            characters: text.chars().count(),
            files: item.file_path.iter().flat_map(|paths| paths.lines()).map(String::from).collect(),
            image: item.attachment_path.as_ref().map(|_| format!("item/{}", item.id)),
            app_name: item.source_app_name.clone(),
            app_id: item.source_app_bundle_id.clone(),
            created_at: item.created_at,
            favorite: item.is_favorite,
            pinned: item.is_pinned,
            pinboard: item.pinboard_id.clone(),
        }
    }

    /// Backups have their own copy of the images.
    pub fn from_backup(item: &Item) -> Self {
        let image = item.attachment_key.as_ref().map(|key| format!("blob/{key}"));
        let card = Self::new(item);
        Self { image: image.or(card.image), ..card }
    }
}
