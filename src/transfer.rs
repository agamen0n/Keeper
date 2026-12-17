use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::db::{content_hash, Db};
use crate::model::{now_ts, Category, Item, ItemKind};
use crate::Res;

#[derive(Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub exported_at: i64,
    pub categories: Vec<ManifestCategory>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ManifestCategory {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub created_at: i64,
    pub items: Vec<ManifestItem>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ManifestItem {
    pub id: String,
    pub category_id: String,
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub file_name: String,
    pub content: String,
    pub size_bytes: i64,
    pub created_at: i64,
    pub pinned: bool,
    pub pinned_at: Option<i64>,
    pub img_w: u32,
    pub img_h: u32,
    #[serde(default)]
    pub image_file: Option<String>,
    #[serde(default)]
    pub file_file: Option<String>,
}

pub struct ExportStats {
    pub categories: usize,
    pub items: usize,
    pub bytes: u64,
}

pub struct ImportPlan {
    pub path: PathBuf,
    pub manifest: Manifest,
    pub items: usize,
    pub bytes: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    Merge,
    Replace,
}

pub struct ImportStats {
    pub categories: usize,
    pub items: usize,
    pub skipped: usize,
}

pub fn export(db: &Db, path: &Path) -> Res<ExportStats> {
    let categories = db.categories()?;
    let mut manifest = Manifest {
        format: "keeper".into(),
        version: 1,
        exported_at: now_ts(),
        categories: Vec::new(),
    };

    let file = File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut total_items = 0usize;
    let mut total_bytes = 0u64;

    for cat in &categories {
        let mut entry = ManifestCategory {
            id: cat.id.clone(),
            name: cat.name.clone(),
            position: cat.position,
            created_at: cat.created_at,
            items: Vec::new(),
        };

        for item in db.items(&cat.id)? {
            let image_file = if item.kind == ItemKind::Image {
                let name = format!("assets/{}.png", item.id);
                zip.start_file(&name, options)?;
                zip.write_all(item.blob.as_deref().unwrap_or(&[]))?;
                Some(name)
            } else {
                None
            };
            let file_file = if item.kind == ItemKind::File {
                let name = format!("assets/{}.bin", item.id);
                zip.start_file(&name, options)?;
                zip.write_all(item.blob.as_deref().unwrap_or(&[]))?;
                Some(name)
            } else {
                None
            };

            total_items += 1;
            total_bytes += item.size_bytes.max(0) as u64;

            entry.items.push(ManifestItem {
                id: item.id.clone(),
                category_id: cat.id.clone(),
                kind: item.kind.as_str().to_string(),
                title: item.title.clone(),
                file_name: item.file_name.clone(),
                content: item.content.clone(),
                size_bytes: item.size_bytes,
                created_at: item.created_at,
                pinned: item.pinned,
                pinned_at: item.pinned_at,
                img_w: item.img_w,
                img_h: item.img_h,
                image_file,
                file_file,
            });
        }

        manifest.categories.push(entry);
    }

    zip.start_file("manifest.json", options)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
    zip.finish()?;

    Ok(ExportStats {
        categories: categories.len(),
        items: total_items,
        bytes: total_bytes,
    })
}

pub fn inspect(path: &Path) -> Res<ImportPlan> {
    let file = File::open(path)?;
    let mut zip = ZipArchive::new(file)?;
    let mut raw = String::new();
    zip.by_name("manifest.json")
        .map_err(|_| "manifest.json não encontrado no arquivo")?
        .read_to_string(&mut raw)?;
    let manifest: Manifest = serde_json::from_str(&raw)?;

    if manifest.format != "keeper" {
        return Err("este arquivo não é um backup do Keeper".into());
    }

    let items = manifest.categories.iter().map(|c| c.items.len()).sum();
    let bytes = manifest
        .categories
        .iter()
        .flat_map(|c| c.items.iter())
        .map(|i| i.size_bytes.max(0) as u64)
        .sum();

    Ok(ImportPlan {
        path: path.to_path_buf(),
        manifest,
        items,
        bytes,
    })
}

pub fn apply(db: &Db, plan: &ImportPlan, mode: ImportMode) -> Res<ImportStats> {
    let file = File::open(&plan.path)?;
    let mut zip = ZipArchive::new(file)?;

    if mode == ImportMode::Replace {
        db.clear_all()?;
    }

    let mut created = 0usize;
    let mut inserted = 0usize;
    let mut skipped = 0usize;

    for entry in &plan.manifest.categories {
        let target_id = if mode == ImportMode::Replace {
            db.insert_category_raw(&Category {
                id: entry.id.clone(),
                name: entry.name.clone(),
                position: entry.position,
                created_at: entry.created_at,
            })?;
            created += 1;
            entry.id.clone()
        } else {
            match db.find_category_by_name(&entry.name)? {
                Some(existing) => existing.id,
                None => {
                    let cat = db.add_category(&entry.name)?;
                    created += 1;
                    cat.id
                }
            }
        };

        for item in &entry.items {
            let kind = ItemKind::from_str(&item.kind);
            let blob = if item.kind == "image" {
                match &item.image_file {
                    Some(name) => {
                        let mut bytes = Vec::new();
                        zip.by_name(name)
                            .map_err(|_| "imagem ausente no arquivo de backup")?
                            .read_to_end(&mut bytes)?;
                        Some(bytes)
                    }
                    None => None,
                }
            } else if item.kind == "file" {
                match &item.file_file {
                    Some(name) => {
                        let mut bytes = Vec::new();
                        zip.by_name(name)
                            .map_err(|_| "arquivo ausente no backup")?
                            .read_to_end(&mut bytes)?;
                        Some(bytes)
                    }
                    None => None,
                }
            } else {
                None
            };

            let hash = content_hash(kind, &item.title, &item.content, blob.as_deref());
            if mode == ImportMode::Merge && db.has_hash(&hash)? {
                skipped += 1;
                continue;
            }

            let new_item = Item {
                id: if mode == ImportMode::Replace {
                    item.id.clone()
                } else {
                    uuid::Uuid::new_v4().to_string()
                },
                category_id: target_id.clone(),
                kind,
                title: item.title.clone(),
                file_name: if item.kind == "file" && item.file_name.trim().is_empty() {
                    item.title.clone()
                } else {
                    item.file_name.clone()
                },
                content: item.content.clone(),
                blob,
                size_bytes: item.size_bytes,
                created_at: item.created_at,
                pinned: item.pinned,
                pinned_at: item.pinned_at,
                img_w: item.img_w,
                img_h: item.img_h,
            };
            db.insert_item(&new_item)?;
            inserted += 1;
        }
    }

    Ok(ImportStats {
        categories: created,
        items: inserted,
        skipped,
    })
}

pub fn backup(db_path: &Path, dir: &Path) -> Res<PathBuf> {
    if !db_path.exists() {
        return Err("banco de dados não encontrado".into());
    }
    std::fs::create_dir_all(dir)?;
    let name = format!("keeper-{}.db", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    let target = dir.join(name);
    std::fs::copy(db_path, &target)?;

    // keep only the ten most recent backups
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|e| e == "db").unwrap_or(false))
            .collect();
        files.sort();
        while files.len() > 10 {
            let oldest = files.remove(0);
            let _ = std::fs::remove_file(oldest);
        }
    }

    Ok(target)
}
