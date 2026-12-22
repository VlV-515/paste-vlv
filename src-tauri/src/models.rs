//! What the app stores. The JSON names match the backups written by version 1.

use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};

/// Seconds since 1970, with fractions.
pub type Time = f64;

pub fn now() -> Time {
    chrono::Utc::now().timestamp_micros() as f64 / 1e6
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string().to_uppercase()
}

pub fn sha256(parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    parts.iter().for_each(|part| hasher.update(part));
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Ids are always uppercase, as Swift writes them, so they can be compared as text.
pub fn parse_id<'de, D: Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let text = String::deserialize(input)?;
    let id = uuid::Uuid::parse_str(&text).map_err(serde::de::Error::custom)?;
    Ok(id.to_string().to_uppercase())
}

pub fn parse_optional_id<'de, D: Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    struct Id(#[serde(deserialize_with = "parse_id")] String);
    Ok(Option::<Id>::deserialize(input)?.map(|id| id.0))
}

/// Dates in backups are milliseconds since 1970.
pub mod millis {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(time: &f64, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_f64(time * 1000.0)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<f64, D::Error> {
        Ok(f64::deserialize(input)? / 1000.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    Link,
    Image,
    File,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Link => "link",
            Kind::Image => "image",
            Kind::File => "file",
        }
    }
    pub fn from_name(name: &str) -> Self {
        match name {
            "link" => Kind::Link,
            "image" => Kind::Image,
            "file" => Kind::File,
            _ => Kind::Text,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    #[serde(deserialize_with = "parse_id")]
    pub id: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
    pub preview: String,
    pub searchable_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_string: Option<String>,
    /// One path per line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_path: Option<String>,
    /// Name of the image inside the backups. Only set there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_app_name: Option<String>,
    #[serde(default, rename = "sourceAppBundleID", skip_serializing_if = "Option::is_none")]
    pub source_app_bundle_id: Option<String>,
    #[serde(with = "millis")]
    pub created_at: Time,
    #[serde(with = "millis")]
    pub last_used_at: Time,
    pub content_hash: String,
    pub is_favorite: bool,
    pub is_pinned: bool,
    #[serde(default, rename = "pinboardID", deserialize_with = "parse_optional_id", skip_serializing_if = "Option::is_none")]
    pub pinboard_id: Option<String>,
    pub sort_order: i32,
    /// Grouped item removed from the history. Backups list these ids apart.
    #[serde(skip)]
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pinboard {
    #[serde(deserialize_with = "parse_id")]
    pub id: String,
    pub name: String,
    pub color_hex: String,
    pub sort_order: i32,
    #[serde(with = "millis")]
    pub created_at: Time,
}

/// Something just read from the clipboard.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text(String),
    Link(String),
    Files(Vec<String>),
    Image(Vec<u8>),
}

impl Content {
    /// `http`, `https` and `mailto` addresses are links. Everything else is text.
    pub fn from_text(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let scheme = text.split_once(':').map(|(scheme, _)| scheme.to_ascii_lowercase());
        let is_link = matches!(scheme.as_deref(), Some("http" | "https" | "mailto")) && !text.contains(char::is_whitespace);
        Some(if is_link { Content::Link(text.into()) } else { Content::Text(text.into()) })
    }

    pub fn hash(&self) -> String {
        match self {
            Content::Text(text) => sha256(&[b"text:", text.as_bytes()]),
            Content::Link(url) => sha256(&[b"link:", url.as_bytes()]),
            Content::Files(paths) => sha256(&[b"file:", paths.join("\n").as_bytes()]),
            Content::Image(data) => sha256(&[b"image:", data]),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceApp {
    pub name: Option<String>,
    pub bundle_id: Option<String>,
}

/// Text in one line, cut at 220 characters.
pub fn one_line(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(220) {
        Some((end, _)) => format!("{}...", &line[..end]),
        None => line,
    }
}
