//! Groups, and the order of the items inside them.

use super::{Store, schema};
use crate::error::Result;
use crate::models::{Item, Pinboard, new_id, now};
use rusqlite::{Connection, params};

impl Store {
    pub fn pinboards(&self) -> Result<Vec<Pinboard>> {
        let mut query = self.conn.prepare_cached("SELECT * FROM pinboards ORDER BY sort_order, created_at")?;
        Ok(query.query_map([], schema::read_pinboard)?.collect::<rusqlite::Result<_>>()?)
    }

    /// Returns the id of the new group, or `None` if the name is empty.
    pub fn create_pinboard(&self, name: &str, color_hex: &str) -> Result<Option<String>> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(None);
        }
        let sort_order = self.pinboards()?.len() as i32;
        let board = Pinboard { id: new_id(), name: name.into(), color_hex: color_hex.into(), sort_order, created_at: now() };
        schema::put_pinboard(&self.conn, &board)?;
        Ok(Some(board.id))
    }

    pub fn update_pinboard(&self, id: &str, name: &str, color_hex: &str) -> Result<()> {
        if !name.trim().is_empty() {
            self.conn
                .execute("UPDATE pinboards SET name = ?2, color_hex = ?3 WHERE id = ?1", params![id, name.trim(), color_hex])?;
        }
        Ok(())
    }

    /// Its items go back to the history.
    pub fn delete_pinboard(&mut self, id: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("UPDATE items SET pinboard_id = NULL, hidden = 0 WHERE pinboard_id = ?1", [id])?;
        tx.execute("DELETE FROM pinboards WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    }

    /// `to` is a position in the current list: the group lands before the one there now.
    pub fn move_pinboard(&mut self, id: &str, to: usize) -> Result<()> {
        let ids = self.pinboards()?.into_iter().map(|board| board.id).collect();
        self.save_order("pinboards", moved(ids, id, to))
    }

    pub fn move_item(&mut self, id: &str, pinboard: &str, to: usize) -> Result<()> {
        let ids = self.items("", Some(pinboard))?.into_iter().map(|item| item.id).collect();
        self.save_order("items", moved(ids, id, to))
    }

    fn save_order(&mut self, table: &str, ids: Vec<String>) -> Result<()> {
        let tx = self.conn.transaction()?;
        for (index, id) in ids.iter().enumerate() {
            tx.execute(&format!("UPDATE {table} SET sort_order = ?2 WHERE id = ?1"), params![id, index as i64])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Moves the items to the end of a group, or out of any group.
    pub fn assign(&mut self, ids: &[String], pinboard: Option<&str>) -> Result<()> {
        let tx = self.conn.transaction()?;
        match pinboard {
            Some(pinboard) => {
                let mut next = next_order(&tx, pinboard)?;
                for id in ids {
                    let changed = tx.execute(
                        "UPDATE items SET pinboard_id = ?2, sort_order = ?3 WHERE id = ?1 AND pinboard_id IS NOT ?2",
                        params![id, pinboard, next],
                    )?;
                    next += changed as i32;
                }
            }
            None => {
                for id in ids {
                    tx.execute("UPDATE items SET pinboard_id = NULL, hidden = 0 WHERE id = ?1", [id])?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn restore_pinboards(&mut self, boards: &[Pinboard]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for board in boards {
            schema::put_pinboard(&tx, board)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Makes the store hold exactly these items and groups.
    pub fn replace_all(&mut self, items: &[Item], boards: &[Pinboard]) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "INSERT OR IGNORE INTO pending_files (path) SELECT attachment_path FROM items WHERE attachment_path IS NOT NULL;
             DELETE FROM items; DELETE FROM pinboards;",
        )?;
        for board in boards {
            schema::put_pinboard(&tx, board)?;
        }
        for item in items {
            schema::put_item(&tx, item)?;
        }
        tx.commit()?;
        // Files still in use are kept; see `purge_files`.
        self.forget_undo()
    }

    /// Deletes every item, group and image. Settings stay.
    pub fn erase(&mut self) -> Result<()> {
        self.replace_all(&[], &[])?;
        self.delete_unused_files()
    }
}

/// Position after the last item of the group.
pub fn next_order(conn: &Connection, pinboard: &str) -> rusqlite::Result<i32> {
    conn.query_row("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM items WHERE pinboard_id = ?1", [pinboard], |row| row.get(0))
}

fn moved(mut ids: Vec<String>, id: &str, to: usize) -> Vec<String> {
    if let Some(from) = ids.iter().position(|other| other == id) {
        let id = ids.remove(from);
        let to = if to > from { to - 1 } else { to };
        ids.insert(to.min(ids.len()), id);
    }
    ids
}
