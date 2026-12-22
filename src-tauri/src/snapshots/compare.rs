//! The backup history window: what a backup changed, and bringing parts of it back.

use super::State;
use super::archive::{Archives, Reason, Summary};
use super::diff::{Diff, Field, ItemChange, PinboardChange, diff};
use crate::cards::Card;
use crate::error::Result;
use crate::models::{Item, Pinboard};
use crate::store::{Store, schema::fold};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// What a backup is compared with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Previous,
    Current,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Counts {
    pub added: usize,
    pub removed: usize,
    pub modified: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Change {
    pub field: Field,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    /// `added-ID`, `removed-ID` or `modified-ID`.
    pub id: String,
    pub card: Card,
    pub changes: Vec<Change>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    /// There is no earlier backup, so everything counts as added.
    pub first: bool,
    /// Nothing changed, no matter the search.
    pub empty: bool,
    pub added: Vec<Row>,
    pub removed: Vec<Row>,
    pub modified: Vec<Row>,
    pub pinboards: Vec<PinboardChange>,
    /// Every group mentioned, for names and colors.
    pub known: Vec<Pinboard>,
}

struct Comparison {
    base: State,
    target: State,
    first: bool,
    diff: Diff,
}

pub fn current(store: &Store) -> Result<State> {
    Ok(State { items: store.all_items()?, pinboards: store.pinboards()? })
}

fn compare(archives: &Archives, now: State, id: &str, mode: Mode) -> Result<Comparison> {
    let list = archives.list();
    let at = list.iter().position(|summary| summary.id == id);
    let target = archives.load(&archives.find(id)?)?;
    let previous = at.and_then(|at| list.get(at + 1)).and_then(|summary| archives.load(summary).ok());
    let first = mode == Mode::Previous && previous.is_none();
    let base = if mode == Mode::Current { now } else { previous.unwrap_or_default() };
    let diff = diff(&base, &target);
    Ok(Comparison { base, target, first, diff })
}

pub fn view(archives: &Archives, now: State, id: &str, mode: Mode, search: &str) -> Result<View> {
    let Comparison { base, target, first, diff } = compare(archives, now, id, mode)?;
    let mut known: Vec<Pinboard> = target.pinboards.clone();
    known.extend(base.pinboards.iter().filter(|b| !target.pinboards.iter().any(|t| t.id == b.id)).cloned());
    let names: HashMap<&str, &str> = known.iter().map(|board| (board.id.as_str(), board.name.as_str())).collect();
    let name = |id: &Option<String>| id.as_deref().and_then(|id| names.get(id)).map(|name| name.to_string());

    let search = fold(search.trim());
    let has = |text: Option<&str>| text.is_some_and(|text| fold(text).contains(&search));
    let matches = |item: &Item| {
        search.is_empty()
            || has(item.custom_title.as_deref())
            || has(Some(&item.preview))
            || has(Some(&item.searchable_text))
            || has(item.source_app_name.as_deref())
            || has(name(&item.pinboard_id).as_deref())
    };
    let row = |section: &str, item: &Item, changes| Row {
        id: format!("{section}-{}", item.id),
        card: Card::from_backup(item),
        changes,
    };
    let flag = |on: bool| Some(if on { "1" } else { "0" }.to_string());
    let describe = |ItemChange { old, new, fields }: &ItemChange| {
        fields
            .iter()
            .map(|field| {
                let (from, to) = match field {
                    Field::Title => (old.custom_title.clone(), new.custom_title.clone()),
                    Field::Group => (name(&old.pinboard_id), name(&new.pinboard_id)),
                    Field::Favorite => (flag(old.is_favorite), flag(new.is_favorite)),
                    Field::Pinned => (flag(old.is_pinned), flag(new.is_pinned)),
                    Field::History => (flag(!old.hidden), flag(!new.hidden)),
                    Field::Content | Field::Order => (None, None),
                };
                Change { field: *field, from, to }
            })
            .collect()
    };
    let empty = diff == Diff::default();
    Ok(View {
        first,
        empty,
        added: diff.added.iter().filter(|item| matches(item)).map(|item| row("added", item, Vec::new())).collect(),
        removed: diff.removed.iter().filter(|item| matches(item)).map(|item| row("removed", item, Vec::new())).collect(),
        modified: diff
            .modified
            .iter()
            .filter(|change| matches(&change.new) || matches(&change.old))
            .map(|change| row("modified", &change.new, describe(change)))
            .collect(),
        pinboards: diff
            .pinboards
            .into_iter()
            .filter(|change| [&change.old, &change.new].into_iter().flatten().any(|board| has(Some(&board.name))))
            .collect(),
        known,
    })
}

/// Changes each backup made, by id. Unreadable backups are left out.
pub fn counts(archives: &Archives) -> HashMap<String, Counts> {
    let mut result = HashMap::new();
    let mut previous = State::default();
    for Summary { id, .. } in archives.list().iter().rev() {
        let Ok(state) = archives.find(id).and_then(|summary| archives.load(&summary)) else { continue };
        let diff = diff(&previous, &state);
        let counts = Counts {
            added: diff.added.len(),
            removed: diff.removed.len(),
            modified: diff.modified.len() + diff.pinboards.len(),
        };
        result.insert(id.clone(), counts);
        previous = state;
    }
    result
}

/// Applies the chosen rows. Compared with the previous backup, every row brings something
/// back. Compared with now, rows make the present match the backup, so what is newer goes.
pub fn apply(archives: &Archives, store: &mut Store, id: &str, mode: Mode, rows: &[String]) -> Result<()> {
    let Comparison { base, target, diff, .. } = compare(archives, current(store)?, id, mode)?;
    let chosen: HashSet<&str> = rows.iter().map(String::as_str).collect();
    let is_chosen = |section: &str, id: &str| chosen.contains(format!("{section}-{id}").as_str());

    let mut boards = Vec::new();
    let mut old_boards = Vec::new();
    for change in diff.pinboards.iter().filter(|change| is_chosen("pinboard", change.id())) {
        match (&change.new, &change.old, mode) {
            (Some(new), _, _) => boards.push(new.clone()),
            (None, Some(old), Mode::Previous) => boards.push(old.clone()),
            (None, Some(old), Mode::Current) => old_boards.push(old.id.clone()),
            (None, None, _) => {}
        }
    }

    let mut items: Vec<Item> = diff.added.iter().filter(|item| is_chosen("added", &item.id)).cloned().collect();
    items.extend(diff.modified.iter().filter(|change| is_chosen("modified", &change.new.id)).map(|change| change.new.clone()));
    let removed = diff.removed.iter().filter(|item| is_chosen("removed", &item.id));
    let mut newer = Vec::new();
    match mode {
        Mode::Previous => items.extend(removed.cloned()),
        Mode::Current => newer.extend(removed.map(|item| item.id.clone())),
    }

    // Groups go first, along with the ones the items need.
    let present: HashSet<String> = store.pinboards()?.into_iter().map(|board| board.id).collect();
    for item in &items {
        let Some(needed) = &item.pinboard_id else { continue };
        if !present.contains(needed) && !boards.iter().any(|board| &board.id == needed) {
            boards.extend(target.pinboards.iter().chain(&base.pinboards).find(|board| &board.id == needed).cloned());
        }
    }
    store.restore_pinboards(&boards)?;
    items.iter_mut().for_each(|item| archives.restore_attachment(item));
    store.restore_items(&items)?;
    if !newer.is_empty() {
        store.remove_items(&newer)?;
    }
    for id in &old_boards {
        store.delete_pinboard(id)?;
    }
    Ok(())
}

/// Goes back to a backup, after saving the present so it can be undone.
pub fn revert(archives: &Archives, store: &mut Store, id: &str) -> Result<()> {
    let mut state = archives.load(&archives.find(id)?)?;
    archives.write(current(store)?, Reason::PreRevert, false)?;
    state.items.iter_mut().for_each(|item| archives.restore_attachment(item));
    store.replace_all(&state.items, &state.pinboards)
}
