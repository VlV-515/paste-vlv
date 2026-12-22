//! What changed between two states.

use super::State;
use crate::models::{Item, Pinboard};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Field {
    Title,
    Content,
    Group,
    Favorite,
    Pinned,
    Order,
    History,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemChange {
    pub old: Item,
    pub new: Item,
    pub fields: Vec<Field>,
}

/// `old` is missing in added groups and `new` in deleted ones.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PinboardChange {
    pub old: Option<Pinboard>,
    pub new: Option<Pinboard>,
}

impl PinboardChange {
    pub fn id(&self) -> &str {
        self.new.as_ref().or(self.old.as_ref()).map_or("", |board| &board.id)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diff {
    pub added: Vec<Item>,
    pub removed: Vec<Item>,
    pub modified: Vec<ItemChange>,
    pub pinboards: Vec<PinboardChange>,
}

/// Changes needed to go from `base` to `target`.
pub fn diff(base: &State, target: &State) -> Diff {
    let before: HashMap<_, _> = base.items.iter().map(|item| (&item.id, item)).collect();
    let after: HashMap<_, _> = target.items.iter().map(|item| (&item.id, item)).collect();
    let mut result = Diff::default();
    for item in &target.items {
        match before.get(&item.id) {
            None => result.added.push(item.clone()),
            Some(old) => {
                let fields = changed_fields(old, item);
                if !fields.is_empty() {
                    result.modified.push(ItemChange { old: (*old).clone(), new: item.clone(), fields });
                }
            }
        }
    }
    result.removed = base.items.iter().filter(|item| !after.contains_key(&item.id)).cloned().collect();

    let before: HashMap<_, _> = base.pinboards.iter().map(|board| (&board.id, board)).collect();
    for board in &target.pinboards {
        let old = before.get(&board.id).copied();
        let same = old.is_some_and(|old| {
            old.name == board.name && old.color_hex == board.color_hex && old.sort_order == board.sort_order
        });
        if !same {
            result.pinboards.push(PinboardChange { old: old.cloned(), new: Some(board.clone()) });
        }
    }
    for board in &base.pinboards {
        if !target.pinboards.iter().any(|other| other.id == board.id) {
            result.pinboards.push(PinboardChange { old: Some(board.clone()), new: None });
        }
    }

    result.added.sort_by(|a, b| b.last_used_at.total_cmp(&a.last_used_at));
    result.removed.sort_by(|a, b| b.last_used_at.total_cmp(&a.last_used_at));
    result.modified.sort_by(|a, b| b.new.last_used_at.total_cmp(&a.new.last_used_at));
    result
}

fn changed_fields(old: &Item, new: &Item) -> Vec<Field> {
    let same_group = old.pinboard_id == new.pinboard_id;
    [
        (Field::Title, old.custom_title != new.custom_title),
        (Field::Content, old.content_hash != new.content_hash || old.kind != new.kind),
        (Field::Group, !same_group),
        (Field::Favorite, old.is_favorite != new.is_favorite),
        (Field::Pinned, old.is_pinned != new.is_pinned),
        (Field::Order, same_group && new.pinboard_id.is_some() && old.sort_order != new.sort_order),
        (Field::History, old.hidden != new.hidden),
    ]
    .into_iter()
    .filter_map(|(field, changed)| changed.then_some(field))
    .collect()
}
