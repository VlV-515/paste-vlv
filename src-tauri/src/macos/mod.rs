//! Everything that talks to macOS. The only place where `unsafe` is allowed.
#![allow(unsafe_code)]

pub mod apps;
pub mod images;
pub mod login_item;
pub mod panel;
pub mod paste;
pub mod pasteboard;
