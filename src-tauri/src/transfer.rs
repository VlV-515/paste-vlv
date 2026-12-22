//! Export and import of groups as JSON. Only grouped text travels.

use crate::error::{AppError, Result};
use crate::models::{Item, Kind, Pinboard, Time, now, parse_id, parse_optional_id};
use crate::store::Store;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const VERSION: u32 = 4;

/// Dates are ISO 8601 without fractions, as version 1 reads them.
mod iso {
    use chrono::{DateTime, SecondsFormat, Utc};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(time: &f64, out: S) -> Result<S::Ok, S::Error> {
        let date = DateTime::<Utc>::from_timestamp(time.floor() as i64, 0).unwrap_or_default();
        out.serialize_str(&date.to_rfc3339_opts(SecondsFormat::Secs, true))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<f64, D::Error> {
        let date = DateTime::parse_from_rfc3339(&String::deserialize(input)?).map_err(D::Error::custom)?;
        Ok(date.timestamp() as f64)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    schema_version: u32,
    #[serde(with = "iso")]
    exported_at: Time,
    exported_by: Exporter,
    pinboards: Vec<Group>,
    items: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Exporter {
    app_name: String,
    bundle_identifier: String,
    platform: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Group {
    #[serde(deserialize_with = "parse_id")]
    id: String,
    name: String,
    color_hex: String,
    sort_order: i32,
    #[serde(with = "iso")]
    created_at: Time,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(deserialize_with = "parse_id")]
    id: String,
    kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom_title: Option<String>,
    preview: String,
    searchable_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_app_name: Option<String>,
    #[serde(default, rename = "sourceAppBundleID", skip_serializing_if = "Option::is_none")]
    source_app_bundle_id: Option<String>,
    #[serde(with = "iso")]
    created_at: Time,
    content_hash: String,
    is_favorite: bool,
    is_pinned: bool,
    #[serde(default, rename = "pinboardID", deserialize_with = "parse_optional_id", skip_serializing_if = "Option::is_none")]
    pinboard_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_order: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    pub groups: usize,
    pub items: usize,
    pub ungrouped_left_out: usize,
    pub not_text_left_out: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub new_groups: usize,
    pub updated_groups: usize,
    pub new_items: usize,
    pub updated_items: usize,
}

pub fn export(store: &Store) -> Result<(Vec<u8>, Exported)> {
    let all = store.all_items()?;
    let grouped = all.iter().filter(|item| item.pinboard_id.is_some());
    let entries: Vec<Entry> = grouped.clone().filter(|item| item.kind == Kind::Text).map(entry).collect();
    let groups: Vec<Group> = store.pinboards()?.into_iter().map(group).collect();
    let summary = Exported {
        groups: groups.len(),
        items: entries.len(),
        ungrouped_left_out: all.len() - grouped.clone().count(),
        not_text_left_out: grouped.count() - entries.len(),
    };
    let file = File {
        schema_version: VERSION,
        exported_at: now(),
        exported_by: Exporter {
            app_name: "Paste vlv".into(),
            bundle_identifier: "dev.vlv.pastevlv".into(),
            platform: "macOS".into(),
        },
        pinboards: groups,
        items: entries,
    };
    let json = serde_json::to_vec_pretty(&file).map_err(|e| AppError::new("io", e.to_string()))?;
    Ok((json, summary))
}

pub fn import(store: &mut Store, json: &[u8]) -> Result<Imported> {
    let mut file: File = serde_json::from_slice(json).map_err(|e| AppError::new("import_format", e.to_string()))?;
    validate(&file)?;

    let known: HashSet<String> = store.pinboards()?.into_iter().map(|board| board.id).collect();
    let mut result = Imported::default();
    let boards: Vec<Pinboard> = file
        .pinboards
        .into_iter()
        .map(|g| Pinboard { id: g.id, name: g.name, color_hex: g.color_hex, sort_order: g.sort_order, created_at: g.created_at })
        .collect();
    result.updated_groups = boards.iter().filter(|board| known.contains(&board.id)).count();
    result.new_groups = boards.len() - result.updated_groups;
    store.restore_pinboards(&boards)?;

    // Version 2 files have no order: newest first, after what the group already has.
    let place = |entry: &Entry| entry.sort_order.unwrap_or(i32::MAX);
    file.items.sort_by(|a, b| place(a).cmp(&place(b)).then(b.created_at.total_cmp(&a.created_at)));
    for entry in file.items {
        let old = store.item(&entry.id)?;
        match old {
            Some(_) => result.updated_items += 1,
            None => result.new_items += 1,
        }
        let sort_order = match (entry.sort_order, &entry.pinboard_id) {
            (Some(order), _) => order,
            (None, Some(group)) => store.items("", Some(group))?.last().map_or(0, |last| last.sort_order + 1),
            (None, None) => 0,
        };
        store.restore_items(&[Item {
            id: entry.id,
            kind: entry.kind,
            custom_title: entry.custom_title,
            preview: entry.preview,
            searchable_text: entry.searchable_text,
            text: entry.text,
            url_string: None,
            file_path: None,
            attachment_path: None,
            attachment_key: None,
            source_app_name: entry.source_app_name,
            source_app_bundle_id: entry.source_app_bundle_id,
            created_at: entry.created_at,
            last_used_at: entry.created_at,
            content_hash: entry.content_hash,
            is_favorite: entry.is_favorite,
            is_pinned: entry.is_pinned,
            pinboard_id: entry.pinboard_id,
            sort_order,
            hidden: old.is_some_and(|old| old.hidden),
        }])?;
    }
    Ok(result)
}

fn validate(file: &File) -> Result<()> {
    let fail = |code, detail: &str| Err(AppError::new(code, detail));
    if !(2..=VERSION).contains(&file.schema_version) {
        return fail("import_version", &file.schema_version.to_string());
    }
    let mut groups = HashSet::new();
    for group in &file.pinboards {
        if !groups.insert(&group.id) {
            return fail("import_duplicate", &group.id);
        }
    }
    let mut items = HashSet::new();
    for item in &file.items {
        if !items.insert(&item.id) {
            return fail("import_duplicate", &item.id);
        }
        if item.kind != Kind::Text {
            return fail("import_kind", item.kind.name());
        }
        match &item.pinboard_id {
            Some(group) if groups.contains(group) => {}
            _ => return fail("import_group", &item.id),
        }
    }
    Ok(())
}

fn group(board: Pinboard) -> Group {
    Group {
        id: board.id,
        name: board.name,
        color_hex: board.color_hex,
        sort_order: board.sort_order,
        created_at: board.created_at,
    }
}

fn entry(item: &Item) -> Entry {
    Entry {
        id: item.id.clone(),
        kind: item.kind,
        custom_title: item.custom_title.clone(),
        preview: item.preview.clone(),
        searchable_text: item.searchable_text.clone(),
        text: item.text.clone(),
        source_app_name: item.source_app_name.clone(),
        source_app_bundle_id: item.source_app_bundle_id.clone(),
        created_at: item.created_at,
        content_hash: item.content_hash.clone(),
        is_favorite: item.is_favorite,
        is_pinned: item.is_pinned,
        pinboard_id: item.pinboard_id.clone(),
        sort_order: Some(item.sort_order),
    }
}
