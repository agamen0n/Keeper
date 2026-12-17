use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};

use crate::model::{now_ts, Category, Item, ItemKind};
use crate::Res;

pub struct Db {
    pub conn: Connection,
    pub path: PathBuf,
}

const ITEM_COLUMNS: &str = "id, category_id, kind, title, content, blob, size_bytes, created_at, pinned, pinned_at, img_w, img_h, file_name";

fn row_to_item(row: &rusqlite::Row<'_>) -> rusqlite::Result<Item> {
    let kind: String = row.get(2)?;
    Ok(Item {
        id: row.get(0)?,
        category_id: row.get(1)?,
        kind: ItemKind::from_str(&kind),
        title: row.get(3)?,
        file_name: row.get::<_, Option<String>>(12)?.unwrap_or_default(),
        content: row.get(4)?,
        blob: row.get(5)?,
        size_bytes: row.get(6)?,
        created_at: row.get(7)?,
        pinned: row.get::<_, i64>(8)? != 0,
        pinned_at: row.get(9)?,
        img_w: row.get::<_, i64>(10).unwrap_or(0) as u32,
        img_h: row.get::<_, i64>(11).unwrap_or(0) as u32,
    })
}

pub fn content_hash(kind: ItemKind, title: &str, content: &str, blob: Option<&[u8]>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(kind.as_str().as_bytes());
    hasher.update(b"\x1f");
    hasher.update(title.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(content.as_bytes());
    hasher.update(b"\x1f");
    if let Some(blob) = blob {
        hasher.update(blob);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

impl Db {
    pub fn open(path: &Path) -> Res<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=DELETE;
             PRAGMA synchronous=NORMAL;
             PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS items (
                id TEXT PRIMARY KEY,
                category_id TEXT NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                blob BLOB,
                size_bytes INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                pinned INTEGER NOT NULL DEFAULT 0,
                pinned_at INTEGER,
                img_w INTEGER NOT NULL DEFAULT 0,
                img_h INTEGER NOT NULL DEFAULT 0,
                hash TEXT NOT NULL DEFAULT '',
                file_name TEXT NOT NULL DEFAULT ''
             );
             CREATE INDEX IF NOT EXISTS idx_items_category ON items(category_id);
             CREATE INDEX IF NOT EXISTS idx_items_hash ON items(hash);",
        )?;
        let has_file_name: bool = {
            let mut stmt = conn.prepare("PRAGMA table_info(items)")?;
            let names = stmt.query_map([], |row| row.get::<_, String>(1))?;
            let mut found = false;
            for name in names {
                if name? == "file_name" {
                    found = true;
                }
            }
            found
        };
        if !has_file_name {
            conn.execute("ALTER TABLE items ADD COLUMN file_name TEXT NOT NULL DEFAULT ''", [])?;
        }
        // Itens de arquivo antigos usavam o título como nome do arquivo.
        conn.execute(
            "UPDATE items SET file_name = title WHERE kind = 'file' AND (file_name IS NULL OR file_name = '')",
            [],
        )?;
        let db = Db {
            conn,
            path: path.to_path_buf(),
        };
        if db.categories()?.is_empty() {
            db.add_category("Geral")?;
        }
        Ok(db)
    }

    pub fn categories(&self) -> Res<Vec<Category>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, position, created_at FROM categories ORDER BY position ASC, created_at ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                position: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn add_category(&self, name: &str) -> Res<Category> {
        let position: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(position), -1) + 1 FROM categories", [], |row| row.get(0))
            .unwrap_or(0);
        let cat = Category {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.trim().to_string(),
            position,
            created_at: now_ts(),
        };
        self.conn.execute(
            "INSERT INTO categories (id, name, position, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![cat.id, cat.name, cat.position, cat.created_at],
        )?;
        Ok(cat)
    }

    pub fn rename_category(&self, id: &str, name: &str) -> Res<()> {
        self.conn
            .execute("UPDATE categories SET name = ?2 WHERE id = ?1", params![id, name.trim()])?;
        Ok(())
    }

    pub fn delete_category(&self, id: &str) -> Res<()> {
        self.conn.execute("DELETE FROM items WHERE category_id = ?1", params![id])?;
        self.conn.execute("DELETE FROM categories WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn save_order(&self, ids: &[String]) -> Res<()> {
        for (idx, id) in ids.iter().enumerate() {
            self.conn.execute(
                "UPDATE categories SET position = ?2 WHERE id = ?1",
                params![id, idx as i64],
            )?;
        }
        Ok(())
    }

    pub fn items(&self, category_id: &str) -> Res<Vec<Item>> {
        let sql = format!(
            "SELECT {ITEM_COLUMNS} FROM items WHERE category_id = ?1 \
             ORDER BY pinned DESC, COALESCE(pinned_at, 0) DESC, created_at DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![category_id], row_to_item)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn get_item(&self, id: &str) -> Res<Option<Item>> {
        let sql = format!("SELECT {ITEM_COLUMNS} FROM items WHERE id = ?1");
        let item = self
            .conn
            .query_row(&sql, params![id], row_to_item)
            .optional()?;
        Ok(item)
    }

    pub fn has_hash(&self, hash: &str) -> Res<bool> {
        let found: Option<i64> = self
            .conn
            .query_row("SELECT 1 FROM items WHERE hash = ?1 LIMIT 1", params![hash], |row| {
                row.get(0)
            })
            .optional()?;
        Ok(found.is_some())
    }

    pub fn insert_item(&self, item: &Item) -> Res<()> {
        let hash = content_hash(item.kind, &item.title, &item.content, item.blob.as_deref());
        self.conn.execute(
            "INSERT INTO items (id, category_id, kind, title, content, blob, size_bytes, created_at, pinned, pinned_at, img_w, img_h, hash, file_name)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                item.id,
                item.category_id,
                item.kind.as_str(),
                item.title,
                item.content,
                item.blob,
                item.size_bytes,
                item.created_at,
                if item.pinned { 1 } else { 0 },
                item.pinned_at,
                item.img_w as i64,
                item.img_h as i64,
                hash,
                item.file_name
            ],
        )?;
        Ok(())
    }

    pub fn update_item(&self, item: &Item) -> Res<()> {
        let hash = content_hash(item.kind, &item.title, &item.content, item.blob.as_deref());
        self.conn.execute(
            "UPDATE items SET title = ?2, content = ?3, blob = ?4, size_bytes = ?5, kind = ?6, img_w = ?7, img_h = ?8, hash = ?9, file_name = ?10
             WHERE id = ?1",
            params![
                item.id,
                item.title,
                item.content,
                item.blob,
                item.size_bytes,
                item.kind.as_str(),
                item.img_w as i64,
                item.img_h as i64,
                hash,
                item.file_name
            ],
        )?;
        Ok(())
    }

    pub fn set_pinned(&self, id: &str, pinned: bool) -> Res<()> {
        if pinned {
            self.conn.execute(
                "UPDATE items SET pinned = 1, pinned_at = ?2 WHERE id = ?1",
                params![id, now_ts()],
            )?;
        } else {
            self.conn.execute("UPDATE items SET pinned = 0 WHERE id = ?1", params![id])?;
        }
        Ok(())
    }

    pub fn delete_item(&self, id: &str) -> Res<()> {
        self.conn.execute("DELETE FROM items WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_all(&self) -> Res<()> {
        self.conn
            .execute_batch("DELETE FROM items; DELETE FROM categories;")?;
        Ok(())
    }

    pub fn insert_category_raw(&self, cat: &Category) -> Res<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO categories (id, name, position, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![cat.id, cat.name, cat.position, cat.created_at],
        )?;
        Ok(())
    }

    pub fn find_category_by_name(&self, name: &str) -> Res<Option<Category>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, position, created_at FROM categories WHERE lower(name) = lower(?1) LIMIT 1")?;
        let found = stmt
            .query_row(params![name], |row| {
                Ok(Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    position: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })
            .optional()?;
        Ok(found)
    }
}
