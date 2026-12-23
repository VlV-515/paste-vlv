//! Automatic backups of the whole state, in the format of version 1.

pub mod archive;
pub mod bundle;
pub mod compare;
pub mod diff;
#[cfg(test)]
mod tests;

use crate::models::{Item, Pinboard, sha256};
use std::collections::HashSet;

/// Everything a backup holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub items: Vec<Item>,
    pub pinboards: Vec<Pinboard>,
}

impl State {
    pub fn new(items: Vec<Item>, pinboards: Vec<Pinboard>, hidden: &HashSet<String>) -> Self {
        let mark = |mut item: Item| {
            item.hidden = hidden.contains(&item.id);
            item
        };
        Self { items: items.into_iter().map(mark).collect(), pinboards }
    }

    /// Changes only when something worth a backup changes. Usage dates are left out, so
    /// pasting an item does not create a backup on its own.
    pub fn hash(&self) -> String {
        let mut text = String::new();
        let mut feed = |value: &str| {
            text.push_str(value);
            text.push('\0');
        };
        let flag = |on: bool| if on { "1" } else { "0" };

        let mut boards: Vec<_> = self.pinboards.iter().collect();
        boards.sort_by(|a, b| a.id.cmp(&b.id));
        for board in boards {
            for value in ["P", &board.id, &board.name, &board.color_hex, &board.sort_order.to_string()] {
                feed(value);
            }
        }
        let mut items: Vec<_> = self.items.iter().collect();
        items.sort_by(|a, b| a.id.cmp(&b.id));
        for item in items {
            for value in [
                "I",
                &item.id,
                item.kind.name(),
                item.custom_title.as_deref().unwrap_or_default(),
                &item.content_hash,
                flag(item.is_favorite),
                flag(item.is_pinned),
                item.pinboard_id.as_deref().unwrap_or_default(),
                &item.sort_order.to_string(),
                flag(item.hidden),
            ] {
                feed(value);
            }
        }
        sha256(&[text.as_bytes()])
    }
}
