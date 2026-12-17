use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Button, Color32, CornerRadius, Key, Layout, Margin, Rect, RichText, Sense, Stroke,
    TextStyle, Vec2,
};

use crate::clipboard::{self, Clip};
use crate::db::Db;
use crate::model::{default_title, fmt_datetime, now_ts, Category, Item, ItemKind, TableData};
use crate::platform;
use crate::settings::Settings;
use crate::theme;
use crate::transfer::{self, ImportMode, ImportPlan};
use crate::tray::{Tray, TrayAction};

pub struct App {
    db: Db,
    settings: Settings,
    settings_path: PathBuf,
    data_dir: PathBuf,
    fallback_data: bool,
    categories: Vec<Category>,
    active: Option<String>,
    items: Vec<Item>,
    search: String,
    editor: Option<Editor>,
    confirm: Option<Confirm>,
    import_plan: Option<ImportPlan>,
    settings_open: bool,
    new_category: Option<String>,
    renaming: Option<(String, String)>,
    toast: Option<(String, bool, Instant)>,
    tray: Option<Tray>,
    thumbs: HashMap<String, egui::TextureHandle>,
    drag_tab: Option<usize>,
    hidden: bool,
    first_frame: bool,
    file_dialog: Option<String>,
    item_menu: Option<String>,
}

pub struct Editor {
    pub item_id: Option<String>,
    pub category_id: String,
    pub kind: ItemKind,
    pub title: String,
    pub file_name: String,
    pub text: String,
    pub table: TableData,
    pub blob: Option<Vec<u8>>,
    pub img_w: u32,
    pub img_h: u32,
    pub texture: Option<egui::TextureHandle>,
}

enum Confirm {
    Item(String, String),
    Category(String, String),
    ReplaceAll,
}

enum Action {
    Copy(String),
    Pin(String, bool),
    Edit(String),
    Duplicate(String),
    Delete(String),
    NewText,
    Paste,
    NewTable,
    ImportImage,
    ImportFile,
    FileOptions(String),
    OpenFile(String),
    SaveFile(String),
    NewCategory,
}

pub fn load_icon() -> egui::IconData {
    const BYTES: &[u8] = include_bytes!("../assets/icon.jpg");
    let fallback = || egui::IconData {
        rgba: vec![0; 64 * 64 * 4],
        width: 64,
        height: 64,
    };
    match image::load_from_memory(BYTES) {
        Ok(img) => {
            let rgba = img
                .resize_exact(64, 64, image::imageops::FilterType::Triangle)
                .to_rgba8();
            let (width, height) = rgba.dimensions();
            egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            }
        }
        Err(_) => fallback(),
    }
}

fn chip_button(label: &str) -> Button<'static> {
    Button::new(RichText::new(label.to_owned()).size(12.0).color(theme::TEXT))
        .fill(theme::SURFACE_HI)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 28.0))
}

fn file_item_name(item: &Item) -> String {
    let raw = if item.file_name.trim().is_empty() {
        item.title.clone()
    } else {
        item.file_name.clone()
    };
    let cleaned: String = raw
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    if cleaned.trim().is_empty() {
        "arquivo".to_string()
    } else {
        cleaned
    }
}

fn ghost(label: &str) -> Button<'static> {
    Button::new(RichText::new(label.to_owned()).size(11.5).color(theme::MUTED)).frame(false)
}

fn outlined(label: &str) -> Button<'static> {
    Button::new(RichText::new(label.to_owned()).size(11.5).color(theme::TEXT))
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 26.0))
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        db: Db,
        settings: Settings,
        settings_path: PathBuf,
        data_dir: PathBuf,
        fallback_data: bool,
    ) -> Result<Self, String> {
        theme::install(&cc.egui_ctx);
        platform::register_ctx(cc.egui_ctx.clone());

        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = cc.window_handle() {
                if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                    platform::set_dark_titlebar(win32.hwnd.get());
                    platform::register_hwnd(win32.hwnd.get() as isize);
                }
            }
        }

        let mut app = App {
            db,
            settings,
            settings_path,
            data_dir,
            fallback_data,
            categories: Vec::new(),
            active: None,
            items: Vec::new(),
            search: String::new(),
            editor: None,
            confirm: None,
            import_plan: None,
            settings_open: false,
            new_category: None,
            renaming: None,
            toast: None,
            tray: None,
            thumbs: HashMap::new(),
            drag_tab: None,
            hidden: false,
            first_frame: true,
            file_dialog: None,
            item_menu: None,
        };
        app.reload();

        let cats: Vec<(String, String)> = app
            .categories
            .iter()
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        match Tray::new(&cats, platform::autostart_enabled()) {
            Ok(tray) => app.tray = Some(tray),
            Err(err) => app.toast_err(format!("Bandeja indisponível: {err}")),
        }

        Ok(app)
    }

    fn reload(&mut self) {
        self.categories = self.db.categories().unwrap_or_default();
        if !self
            .categories
            .iter()
            .any(|c| Some(&c.id) == self.active.as_ref())
        {
            self.active = self.categories.first().map(|c| c.id.clone());
        }
        self.reload_items();
        if let Some(tray) = &mut self.tray {
            let cats: Vec<(String, String)> = self
                .categories
                .iter()
                .map(|c| (c.id.clone(), c.name.clone()))
                .collect();
            tray.sync_categories(&cats);
        }
    }

    fn reload_items(&mut self) {
        self.items = match &self.active {
            Some(id) => self.db.items(id).unwrap_or_default(),
            None => Vec::new(),
        };
        let keep: Vec<String> = self.items.iter().map(|i| i.id.clone()).collect();
        self.thumbs.retain(|id, _| keep.contains(id));
    }

    fn filtered(&self) -> Vec<Item> {
        let query = self.search.trim().to_lowercase();
        if query.is_empty() {
            return self.items.clone();
        }
        self.items
            .iter()
            .filter(|item| {
                item.title.to_lowercase().contains(&query)
                    || item.content.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    fn toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), false, Instant::now()));
    }

    fn toast_err(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), true, Instant::now()));
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.hidden = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        self.hidden = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn quit(&mut self) {
        self.settings.save(&self.settings_path);
        self.tray = None;
        std::process::exit(0);
    }

    // ---------------------------------------------------------------- actions

    fn selected_category(&mut self) -> Option<String> {
        if self.active.is_none() {
            if let Ok(cat) = self.db.add_category("Geral") {
                self.active = Some(cat.id);
                self.reload();
            }
        }
        if self.active.is_none() {
            self.toast_err("Crie uma categoria primeiro");
        }
        self.active.clone()
    }

    fn new_text(&mut self) {
        let Some(cat) = self.selected_category() else {
            return;
        };
        self.editor = Some(Editor {
            item_id: None,
            category_id: cat,
            kind: ItemKind::Text,
            title: String::new(),
            file_name: String::new(),
            text: String::new(),
            table: TableData::new_default(),
            blob: None,
            img_w: 0,
            img_h: 0,
            texture: None,
        });
    }

    fn new_table(&mut self) {
        let Some(cat) = self.selected_category() else {
            return;
        };
        self.editor = Some(Editor {
            item_id: None,
            category_id: cat,
            kind: ItemKind::Table,
            title: String::new(),
            file_name: String::new(),
            text: String::new(),
            table: TableData::new_default(),
            blob: None,
            img_w: 0,
            img_h: 0,
            texture: None,
        });
    }

    fn paste_clipboard(&mut self) {
        let Some(cat) = self.selected_category() else {
            return;
        };
        match clipboard::read() {
            Ok(Clip::Text(text)) => {
                let title = default_title(ItemKind::Text, &text, &TableData::default());
                self.insert_item(Item {
                    id: uuid::Uuid::new_v4().to_string(),
                    category_id: cat,
                    kind: ItemKind::Text,
                    title,
                    file_name: String::new(),
                    size_bytes: text.len() as i64,
                    content: text,
                    blob: None,
                    created_at: now_ts(),
                    pinned: false,
                    pinned_at: None,
                    img_w: 0,
                    img_h: 0,
                });
            }
            Ok(Clip::Image { png, width, height }) => {
                let size = png.len() as i64;
                self.insert_item(Item {
                    id: uuid::Uuid::new_v4().to_string(),
                    category_id: cat,
                    kind: ItemKind::Image,
                    title: "Imagem colada".to_string(),
                    file_name: String::new(),
                    content: String::new(),
                    blob: Some(png),
                    size_bytes: size,
                    created_at: now_ts(),
                    pinned: false,
                    pinned_at: None,
                    img_w: width,
                    img_h: height,
                });
            }
            Err(err) => self.toast_err(err),
        }
    }

    fn import_image_dialog(&mut self) {
        let Some(cat) = self.selected_category() else {
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Imagens", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
            .pick_file()
        else {
            return;
        };
        self.add_path_as_item(&path, Some(cat), false);
    }

    fn import_file_dialog(&mut self) {
        let Some(cat) = self.selected_category() else {
            return;
        };
        let Some(path) = rfd::FileDialog::new().pick_file() else {
            return;
        };
        // The "Arquivo" button attaches any file as a file, including images,
        // so it can be opened/saved with "Abrir"/"Salvar como…".
        self.add_path_as_item(&path, Some(cat), true);
    }

    fn open_file_item(&mut self, id: &str) {
        let Some(item) = self.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let Some(blob) = item.blob.clone() else {
            self.toast_err("Arquivo ausente");
            return;
        };
        let dir = self.data_dir.join("tmp");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(file_item_name(&item));
        if let Err(err) = std::fs::write(&path, &blob) {
            self.toast_err(format!("Falha ao escrever arquivo: {err}"));
            return;
        }
        match platform::open_file(&path) {
            Ok(()) => self.toast("Arquivo aberto"),
            Err(err) => self.toast_err(format!("Falha ao abrir: {err}")),
        }
    }

    fn save_file_item(&mut self, id: &str) {
        let Some(item) = self.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let Some(blob) = item.blob.clone() else {
            self.toast_err("Arquivo ausente");
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(file_item_name(&item))
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, &blob) {
            Ok(()) => self.toast("Arquivo salvo"),
            Err(err) => self.toast_err(format!("Falha ao salvar: {err}")),
        }
    }

    fn insert_item(&mut self, item: Item) {
        if item.is_large() {
            self.toast_err("Item grande (mais de 2 MB) — salvo mesmo assim");
        }
        match self.db.insert_item(&item) {
            Ok(()) => {
                self.reload_items();
                if item.kind == ItemKind::Image {
                    self.toast("Imagem salva");
                } else if item.kind == ItemKind::File {
                    self.toast("Arquivo salvo");
                } else {
                    self.toast("Salvo");
                }
            }
            Err(err) => self.toast_err(format!("Erro ao salvar: {err}")),
        }
    }

    fn add_path_as_item(
        &mut self,
        path: &std::path::Path,
        category: Option<String>,
        image_as_file: bool,
    ) {
        let cat = match category.or_else(|| self.selected_category()) {
            Some(cat) => cat,
            None => return,
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("item")
            .to_string();

        let Ok(bytes) = std::fs::read(path) else {
            self.toast_err(format!("Não foi possível ler {name}"));
            return;
        };

        match ext.as_str() {
            _ if image_as_file
                && matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp") =>
            {
                self.open_file_editor(cat, name, bytes);
            }
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => match clipboard::encode_png(&bytes) {
                Ok((png, width, height)) => {
                    let size = png.len() as i64;
                    self.insert_item(Item {
                        id: uuid::Uuid::new_v4().to_string(),
                        category_id: cat,
                        kind: ItemKind::Image,
                        title: name,
                        file_name: String::new(),
                        content: String::new(),
                        blob: Some(png),
                        size_bytes: size,
                        created_at: now_ts(),
                        pinned: false,
                        pinned_at: None,
                        img_w: width,
                        img_h: height,
                    });
                }
                Err(err) => self.toast_err(format!("Imagem inválida: {err}")),
            },
            "csv" | "tsv" => {
                let text = String::from_utf8_lossy(&bytes).to_string();
                let delim = if ext == "tsv" { '\t' } else { ',' };
                let table = TableData::from_delimited(&text, delim);
                let tsv = table.to_tsv();
                self.insert_item(Item {
                    id: uuid::Uuid::new_v4().to_string(),
                    category_id: cat,
                    kind: ItemKind::Table,
                    title: name,
                    file_name: String::new(),
                    content: table.to_json(),
                    size_bytes: tsv.len() as i64,
                    blob: None,
                    created_at: now_ts(),
                    pinned: false,
                    pinned_at: None,
                    img_w: 0,
                    img_h: 0,
                });
            }
            "txt" | "md" | "json" | "xml" | "yaml" | "yml" | "log" | "ini" | "toml" | "rs" | "py" | "js" | "ts" | "html" | "css" => {
                let text = String::from_utf8_lossy(&bytes).to_string();
                let title = default_title(ItemKind::Text, &text, &TableData::default());
                self.insert_item(Item {
                    id: uuid::Uuid::new_v4().to_string(),
                    category_id: cat,
                    kind: ItemKind::Text,
                    title: if title == "Texto sem título" { name.clone() } else { title },
                    file_name: String::new(),
                    size_bytes: bytes.len() as i64,
                    content: text,
                    blob: None,
                    created_at: now_ts(),
                    pinned: false,
                    pinned_at: None,
                    img_w: 0,
                    img_h: 0,
                });
            }
            _ => {
                self.open_file_editor(cat, name, bytes);
            }
        }
    }

    fn open_file_editor(&mut self, category_id: String, file_name: String, bytes: Vec<u8>) {
        self.editor = Some(Editor {
            item_id: None,
            category_id,
            kind: ItemKind::File,
            title: String::new(),
            file_name,
            text: String::new(),
            table: TableData::new_default(),
            blob: Some(bytes),
            img_w: 0,
            img_h: 0,
            texture: None,
        });
    }

    fn copy_item(&mut self, ctx: &egui::Context, id: &str) {
        let Some(item) = self.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let result = match item.kind {
            ItemKind::Text => clipboard::copy_text(&item.content),
            ItemKind::Table => clipboard::copy_text(&item.table().to_tsv()),
            ItemKind::Image => match &item.blob {
                Some(blob) => clipboard::copy_image(blob),
                None => Err("imagem ausente".to_string()),
            },
            ItemKind::File => Err("arquivo não é copiado — use Abrir/Salvar".to_string()),
        };
        match result {
            Ok(()) => {
                let label = match item.kind {
                    ItemKind::Text => "Copiado",
                    ItemKind::Table => "Tabela copiada",
                    ItemKind::Image => "Imagem copiada",
                    ItemKind::File => "",
                };
                self.toast(label);
                if self.settings.hide_after_copy {
                    self.hide_window(ctx);
                }
            }
            Err(err) => self.toast_err(format!("Falha ao copiar: {err}")),
        }
    }

    fn edit_item(&mut self, ctx: &egui::Context, id: &str) {
        let Some(item) = self.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let mut editor = Editor {
            item_id: Some(item.id.clone()),
            category_id: item.category_id.clone(),
            kind: item.kind,
            title: item.title.clone(),
            file_name: item.file_name.clone(),
            text: if item.kind == ItemKind::Text {
                item.content.clone()
            } else {
                String::new()
            },
            table: if item.kind == ItemKind::Table {
                item.table()
            } else {
                TableData::new_default()
            },
            blob: item.blob.clone(),
            img_w: item.img_w,
            img_h: item.img_h,
            texture: None,
        };
        if item.kind == ItemKind::Image {
            if let Some(blob) = &item.blob {
                if let Ok(img) = image::load_from_memory(blob) {
                    editor.texture = Some(texture_from_image(ctx, &img, &item.id));
                }
            }
        }
        self.editor = Some(editor);
    }

    fn duplicate_item(&mut self, id: &str) {
        let Some(item) = self.db.get_item(id).ok().flatten() else {
            return;
        };
        let copy = Item {
            id: uuid::Uuid::new_v4().to_string(),
            created_at: now_ts(),
            pinned: false,
            pinned_at: None,
            title: format!("{} (cópia)", item.title),
            ..item
        };
        match self.db.insert_item(&copy) {
            Ok(()) => {
                self.reload_items();
                self.toast("Item duplicado");
            }
            Err(err) => self.toast_err(format!("Erro ao duplicar: {err}")),
        }
    }

    fn save_editor(&mut self, editor: &Editor) {
        let now = now_ts();
        let mut table = editor.table.clone();
        table.normalize();
        let (content, blob, size_bytes, img_w, img_h) = match editor.kind {
            ItemKind::Text => {
                let bytes = editor.text.len() as i64;
                (editor.text.clone(), None, bytes, 0, 0)
            }
            ItemKind::Table => {
                let tsv = table.to_tsv();
                (table.to_json(), None, tsv.len() as i64, 0, 0)
            }
            ItemKind::Image => {
                let size = editor.blob.as_ref().map(|b| b.len() as i64).unwrap_or(0);
                (String::new(), editor.blob.clone(), size, editor.img_w, editor.img_h)
            }
            ItemKind::File => {
                let size = editor.blob.as_ref().map(|b| b.len() as i64).unwrap_or(0);
                let ext = std::path::Path::new(&editor.file_name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                (ext, editor.blob.clone(), size, 0, 0)
            }
        };

        let title = if !editor.title.trim().is_empty() {
            editor.title.trim().to_string()
        } else if editor.kind == ItemKind::File && !editor.file_name.trim().is_empty() {
            editor.file_name.clone()
        } else {
            default_title(editor.kind, &content, &table)
        };

        let (id, created_at, pinned, pinned_at) = match &editor.item_id {
            Some(id) => {
                let existing = self.db.get_item(id).ok().flatten();
                (
                    id.clone(),
                    existing.as_ref().map(|i| i.created_at).unwrap_or(now),
                    existing.as_ref().map(|i| i.pinned).unwrap_or(false),
                    existing.and_then(|i| i.pinned_at),
                )
            }
            None => (uuid::Uuid::new_v4().to_string(), now, false, None),
        };

        let item = Item {
            id,
            category_id: editor.category_id.clone(),
            kind: editor.kind,
            title,
            file_name: editor.file_name.clone(),
            content,
            blob,
            size_bytes,
            created_at,
            pinned,
            pinned_at,
            img_w,
            img_h,
        };

        let result = if editor.item_id.is_some() {
            self.db.update_item(&item)
        } else {
            self.db.insert_item(&item)
        };
        match result {
            Ok(()) => {
                self.reload_items();
                self.toast("Item salvo");
            }
            Err(err) => self.toast_err(format!("Erro ao salvar: {err}")),
        }
    }

    fn delete_item(&mut self, id: &str) {
        if let Err(err) = self.db.delete_item(id) {
            self.toast_err(format!("Erro ao excluir: {err}"));
            return;
        }
        self.reload_items();
        self.toast("Item excluído");
    }

    fn toggle_pin(&mut self, id: &str, pinned: bool) {
        if let Err(err) = self.db.set_pinned(id, pinned) {
            self.toast_err(format!("Erro ao fixar: {err}"));
            return;
        }
        self.reload_items();
        self.toast(if pinned { "Fixado no topo" } else { "Desafixado" });
    }

    fn create_category(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        match self.db.add_category(name) {
            Ok(cat) => {
                self.active = Some(cat.id);
                self.reload();
                self.toast("Categoria criada");
            }
            Err(err) => self.toast_err(format!("Erro ao criar categoria: {err}")),
        }
    }

    fn move_category(&mut self, from: usize, to: usize) {
        if from >= self.categories.len() || to >= self.categories.len() {
            return;
        }
        let mut ids: Vec<String> = self.categories.iter().map(|c| c.id.clone()).collect();
        let id = ids.remove(from);
        ids.insert(to, id);
        if let Err(err) = self.db.save_order(&ids) {
            self.toast_err(format!("Erro ao reordenar: {err}"));
            return;
        }
        self.reload();
    }

    fn do_export(&mut self) {
        let default_name = format!("keeper-{}.keeper", chrono::Local::now().format("%Y%m%d-%H%M"));
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("Backup do Keeper", &["keeper"])
            .save_file()
        else {
            return;
        };
        match transfer::export(&self.db, &path) {
            Ok(stats) => self.toast(format!(
                "Exportado: {} categorias, {} itens, {}",
                stats.categories, stats.items, humans(stats.bytes)
            )),
            Err(err) => self.toast_err(format!("Falha ao exportar: {err}")),
        }
    }

    fn pick_import(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Backup do Keeper", &["keeper"])
            .pick_file()
        else {
            return;
        };
        match transfer::inspect(&path) {
            Ok(plan) => self.import_plan = Some(plan),
            Err(err) => self.toast_err(format!("Backup inválido: {err}")),
        }
    }

    fn apply_import(&mut self, mode: ImportMode) {
        let Some(plan) = self.import_plan.take() else {
            return;
        };
        let backup = transfer::backup(&self.db.path, &self.data_dir.join("backups"));
        match transfer::apply(&self.db, &plan, mode) {
            Ok(stats) => {
                self.reload();
                let mut message = format!(
                    "Importados {} itens em {} categorias",
                    stats.items, stats.categories
                );
                if stats.skipped > 0 {
                    message.push_str(&format!(" ({} duplicados ignorados)", stats.skipped));
                }
                if let Ok(path) = backup {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("backup")
                        .to_string();
                    message.push_str(&format!(" · backup: {name}"));
                }
                self.toast(message);
            }
            Err(err) => self.toast_err(format!("Falha ao importar: {err}")),
        }
    }

    // --------------------------------------------------------------- platform

    fn handle_platform(&mut self, ctx: &egui::Context) {
        if platform::take_show_request() {
            if self.hidden {
                self.show_window(ctx);
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        if platform::take_toggle_request() {
            if self.hidden {
                self.show_window(ctx);
            } else {
                self.hide_window(ctx);
            }
        }

        let actions: Vec<TrayAction> = match &self.tray {
            Some(tray) => {
                let mut list = Vec::new();
                while let Some(action) = tray.poll() {
                    list.push(action);
                }
                list
            }
            None => Vec::new(),
        };

        for action in actions {
            match action {
                TrayAction::Open => self.show_window(ctx),
                TrayAction::Export => self.do_export(),
                TrayAction::Import => self.pick_import(),
                TrayAction::Quit => self.quit(),
                TrayAction::ToggleAutostart(flag) => {
                    match platform::set_autostart(flag) {
                        Ok(()) => {
                            if let Some(tray) = &mut self.tray {
                                tray.set_autostart(flag);
                            }
                            self.toast(if flag {
                                "Keeper inicia com o Windows"
                            } else {
                                "Inicialização automática desativada"
                            });
                        }
                        Err(err) => {
                            if let Some(tray) = &mut self.tray {
                                tray.set_autostart(platform::autostart_enabled());
                            }
                            self.toast_err(format!("Falha ao configurar inicialização: {err}"));
                        }
                    }
                }
                TrayAction::SelectCategory(id) => {
                    if self.categories.iter().any(|c| c.id == id) {
                        self.active = Some(id);
                        self.reload_items();
                        self.show_window(ctx);
                    }
                }
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        for file in dropped {
            if let Some(path) = file.path {
                self.add_path_as_item(&path, None, false);
            }
        }
    }

    fn run_action(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::Copy(id) => self.copy_item(ctx, &id),
            Action::Pin(id, value) => self.toggle_pin(&id, value),
            Action::Edit(id) => self.edit_item(ctx, &id),
            Action::Duplicate(id) => self.duplicate_item(&id),
            Action::Delete(id) => {
                let title = self
                    .items
                    .iter()
                    .find(|i| i.id == id)
                    .map(|i| i.title.clone())
                    .unwrap_or_default();
                self.confirm = Some(Confirm::Item(id, title));
            }
            Action::NewText => self.new_text(),
            Action::Paste => self.paste_clipboard(),
            Action::NewTable => self.new_table(),
            Action::ImportImage => self.import_image_dialog(),
            Action::ImportFile => self.import_file_dialog(),
            Action::FileOptions(id) => self.file_dialog = Some(id),
            Action::OpenFile(id) => self.open_file_item(&id),
            Action::SaveFile(id) => self.save_file_item(&id),
            Action::NewCategory => self.new_category = Some(String::new()),
        }
    }

    // -------------------------------------------------------------------- UI

    fn top_bar(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::new()
            .fill(theme::BG)
            .inner_margin(Margin {
                left: 12,
                right: 12,
                top: 10,
                bottom: 8,
            });

        egui::TopBottomPanel::top("keeper_top")
            .frame(frame)
            .show(ctx, |ui| {
                // Faixa de arrasto: cobre a primeira linha (marca, abas e espaços
                // vazios). Abas, botões e o botão de opções são registrados depois
                // e por isso recebem o clique no lugar dela.
                let drag_rect = egui::Rect::from_min_size(
                    ui.available_rect_before_wrap().min,
                    egui::vec2(ui.available_width(), 30.0),
                );
                let drag = ui.interact(
                    drag_rect,
                    ui.id().with("keeper_title_drag"),
                    Sense::click_and_drag(),
                );
                if drag.drag_started() {
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let maximized = ui.ctx().input(|i| i.viewport().maximized).unwrap_or(false);
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }

                let categories = self.categories.clone();
                let mut pending: Option<Action> = None;
                let mut select: Option<String> = None;
                let mut move_tab: Option<(usize, usize)> = None;
                let mut rename: Option<String> = None;
                let mut delete: Option<String> = None;

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Keeper").size(13.0).strong().color(theme::TEXT));
                    ui.add_space(10.0);

                    // Reserva espaço para os botões de janela e os botões de ação.
                    let reserve = 330.0;
                    let tabs_width = (ui.available_width() - reserve).max(120.0);
                    egui::ScrollArea::horizontal()
                        .id_salt("keeper_tabs")
                        .auto_shrink([true, false])
                        .max_width(tabs_width)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (index, category) in categories.iter().enumerate() {
                                    let active = self.active.as_deref() == Some(category.id.as_str());
                                    let response = theme::tab(ui, &category.name, active);

                                    if response.clicked() {
                                        select = Some(category.id.clone());
                                    }
                                    if response.drag_started() {
                                        self.drag_tab = Some(index);
                                    }
                                    if self.drag_tab.is_some()
                                        && response.hovered()
                                        && ui.ctx().input(|i| i.pointer.any_released())
                                    {
                                        if let Some(from) = self.drag_tab.take() {
                                            if from != index {
                                                move_tab = Some((from, index));
                                            }
                                        }
                                    }

                                    response.context_menu(|ui| {
                                        if ui.button("Renomear").clicked() {
                                            rename = Some(category.id.clone());
                                            ui.close_menu();
                                        }
                                        if ui.button("Mover para a esquerda").clicked() {
                                            if index > 0 {
                                                move_tab = Some((index, index - 1));
                                            }
                                            ui.close_menu();
                                        }
                                        if ui.button("Mover para a direita").clicked() {
                                            if index + 1 < categories.len() {
                                                move_tab = Some((index, index + 1));
                                            }
                                            ui.close_menu();
                                        }
                                        ui.separator();
                                        if ui
                                            .button(RichText::new("Excluir categoria").color(theme::DANGER))
                                            .clicked()
                                        {
                                            delete = Some(category.id.clone());
                                            ui.close_menu();
                                        }
                                    });
                                }

                                if ui
                                    .add(Button::new(RichText::new("+").size(15.0)).frame(false))
                                    .on_hover_text("Nova categoria")
                                    .clicked()
                                {
                                    pending = Some(Action::NewCategory);
                                }
                            });
                        });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let maximized = ui.ctx().input(|i| i.viewport().maximized).unwrap_or(false);
                        if window_button(ui, WinButton::Close).clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        let max_kind = if maximized {
                            WinButton::Restore
                        } else {
                            WinButton::Max
                        };
                        if window_button(ui, max_kind).clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                        }
                        if window_button(ui, WinButton::Min).clicked() {
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        ui.add_space(8.0);
                        if ui.add(ghost("⚙")).on_hover_text("Ajustes").clicked() {
                            self.settings_open = true;
                        }
                        ui.add_space(4.0);
                        if ui.add(outlined("Exportar")).clicked() {
                            self.do_export();
                        }
                        ui.add_space(4.0);
                        if ui.add(outlined("Importar")).clicked() {
                            self.pick_import();
                        }
                    });
                });

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(theme::SURFACE)
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search)
                                    .hint_text("Buscar nesta categoria…")
                                    .desired_width(220.0)
                                    .frame(false),
                            );
                        });

                    if ui.add(chip_button("+ Texto")).clicked() {
                        pending = Some(Action::NewText);
                    }
                    if ui
                        .add(chip_button("Colar"))
                        .on_hover_text("Salva o conteúdo da área de transferência (Ctrl+V)")
                        .clicked()
                    {
                        pending = Some(Action::Paste);
                    }
                    if ui.add(chip_button("+ Tabela")).clicked() {
                        pending = Some(Action::NewTable);
                    }
                    if ui.add(chip_button("Imagem")).clicked() {
                        pending = Some(Action::ImportImage);
                    }
                    if ui.add(chip_button("Arquivo")).clicked() {
                        pending = Some(Action::ImportFile);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let count = self.items.len();
                        let bytes: i64 = self.items.iter().map(|i| i.size_bytes).sum();
                        ui.label(
                            RichText::new(format!(
                                "{} {} · {}",
                                count,
                                if count == 1 { "item" } else { "itens" },
                                humans(bytes.max(0) as u64)
                            ))
                            .size(11.0)
                            .color(theme::MUTED),
                        );
                    });
                });
                ui.add_space(2.0);

                if let Some(id) = select {
                    self.active = Some(id);
                    self.reload_items();
                }
                if let Some((from, to)) = move_tab {
                    self.move_category(from, to);
                }
                if let Some(id) = rename {
                    if let Some(category) = self.categories.iter().find(|c| c.id == id) {
                        self.renaming = Some((id, category.name.clone()));
                    }
                }
                if let Some(id) = delete {
                    if let Some(category) = self.categories.iter().find(|c| c.id == id) {
                        self.confirm = Some(Confirm::Category(id, category.name.clone()));
                    }
                }
                if let Some(action) = pending {
                    self.run_action(action, ctx);
                }
            });

    }

    fn list_panel(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::new()
            .fill(theme::BG)
            .inner_margin(Margin {
                left: 12,
                right: 12,
                top: 4,
                bottom: 12,
            });

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            // thumbnails for image items
            let image_items: Vec<(String, Vec<u8>)> = self
                .items
                .iter()
                .filter(|i| i.kind == ItemKind::Image)
                .filter(|i| !self.thumbs.contains_key(&i.id))
                .filter_map(|i| i.blob.clone().map(|b| (i.id.clone(), b)))
                .collect();
            for (id, blob) in image_items {
                if let Ok(img) = image::load_from_memory(&blob) {
                    let thumb = img.thumbnail(96, 96).to_rgba8();
                    let (width, height) = thumb.dimensions();
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(
                        [width as usize, height as usize],
                        &thumb.into_raw(),
                    );
                    let texture = ctx.load_texture(
                        format!("thumb-{id}"),
                        color_image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.thumbs.insert(id, texture);
                }
            }

            if self.fallback_data {
                egui::Frame::new()
                    .fill(theme::PIN_SOFT)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Pasta portátil sem permissão de escrita — usando {}",
                                self.data_dir.display()
                            ))
                            .size(11.0)
                            .color(theme::PIN),
                        );
                    });
                ui.add_space(6.0);
            }

            if self.active.is_none() {
                self.empty_categories(ui);
                return;
            }

            let items = self.filtered();
            let mut action: Option<Action> = None;

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if items.is_empty() {
                        if self.search.trim().is_empty() {
                            empty_category(ui, &mut action);
                        } else {
                            ui.add_space(40.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("Nada encontrado para esta busca")
                                        .size(13.0)
                                        .color(theme::MUTED),
                                );
                            });
                        }
                        return;
                    }

                    let pinned: Vec<&Item> = items.iter().filter(|i| i.pinned).collect();
                    let others: Vec<&Item> = items.iter().filter(|i| !i.pinned).collect();

                    if !pinned.is_empty() {
                        section_header(ui, "FIXADOS", pinned.len());
                        for item in &pinned {
                            if let Some(found) =
                                item_card(ui, item, &self.thumbs, ctx, &mut self.item_menu)
                            {
                                action = Some(found);
                            }
                            ui.add_space(6.0);
                        }
                        ui.add_space(4.0);
                        section_header(ui, "TODOS", others.len());
                    }

                    for item in &others {
                        if let Some(found) =
                            item_card(ui, item, &self.thumbs, ctx, &mut self.item_menu)
                        {
                            action = Some(found);
                        }
                        ui.add_space(6.0);
                    }
                });

            if let Some(action) = action {
                self.run_action(action, ctx);
            }
        });
    }

    fn empty_categories(&mut self, ui: &mut egui::Ui) {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Nenhuma categoria ainda").size(16.0).color(theme::TEXT));
            ui.add_space(4.0);
            ui.label(
                RichText::new("Categorias viram abas. Crie a primeira para começar a salvar.")
                    .size(12.0)
                    .color(theme::MUTED),
            );
            ui.add_space(12.0);
            if ui.add(chip_button("Criar categoria")).clicked() {
                self.new_category = Some(String::new());
            }
        });
    }

    // --------------------------------------------------------------- windows

    fn editor_window(&mut self, ctx: &egui::Context) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };

        let mut keep = true;
        let mut save = false;
        let mut delete = false;

        egui::Window::new(if editor.item_id.is_some() {
            "Editar item"
        } else {
            "Novo item"
        })
        .id(egui::Id::new("keeper_editor"))
        .collapsible(false)
        .resizable(true)
        .default_width(520.0)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Título").size(11.0).color(theme::MUTED));
                let hint = if editor.kind == ItemKind::File {
                    "Opcional — usa o nome do arquivo"
                } else {
                    "Opcional — usa o início do conteúdo"
                };
                ui.add(
                    egui::TextEdit::singleline(&mut editor.title)
                        .hint_text(hint)
                        .desired_width(f32::INFINITY),
                );
            });
            ui.add_space(6.0);

            match editor.kind {
                ItemKind::Text => {
                    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut editor.text)
                                .desired_rows(14)
                                .desired_width(f32::INFINITY)
                                .font(TextStyle::Monospace),
                        );
                    });
                }
                ItemKind::Table => {
                    table_editor(ui, &mut editor.table);
                }
                ItemKind::Image => {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}×{} px · {}",
                                editor.img_w,
                                editor.img_h,
                                humans(editor.blob.as_ref().map(|b| b.len() as u64).unwrap_or(0))
                            ))
                            .size(11.0)
                            .color(theme::MUTED),
                        );
                    });
                    ui.add_space(6.0);
                    if let Some(blob) = &editor.blob {
                        if editor.texture.is_none() {
                            if let Ok(img) = image::load_from_memory(blob) {
                                editor.texture = Some(texture_from_image(ctx, &img, "editor-preview"));
                            }
                        }
                        if let Some(texture) = &editor.texture {
                            let size = texture.size_vec2();
                            let max = Vec2::new(460.0, 320.0);
                            let scale = (max.x / size.x).min(max.y / size.y).min(1.0);
                            ui.add(egui::Image::new(egui::load::SizedTexture::new(
                                texture.id(),
                                size * scale,
                            )));
                        }
                    }
                }
                ItemKind::File => {
                    let name = if editor.file_name.trim().is_empty() {
                        "(sem nome de arquivo)"
                    } else {
                        editor.file_name.as_str()
                    };
                    ui.label(
                        RichText::new(format!(
                            "Arquivo: {} · {}",
                            name,
                            humans(editor.blob.as_ref().map(|b| b.len() as u64).unwrap_or(0))
                        ))
                        .size(11.0)
                        .color(theme::MUTED),
                    );
                }
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.add(chip_button("Salvar")).clicked() {
                    save = true;
                }
                if ui.add(ghost("Cancelar")).clicked() {
                    keep = false;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if editor.item_id.is_some() && ui.add(ghost("Excluir")).clicked() {
                        delete = true;
                    }
                });
            });
        });

        if save {
            self.save_editor(&editor);
            keep = false;
        } else if delete {
            if let Some(id) = editor.item_id.clone() {
                let title = editor.title.clone();
                self.confirm = Some(Confirm::Item(id, title));
            }
            keep = false;
        }

        if keep && self.editor.is_none() {
            self.editor = Some(editor);
        }
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(confirm) = self.confirm.take() else {
            return;
        };
        let mut decision: Option<bool> = None;

        let (title, message, destructive) = match &confirm {
            Confirm::Item(_, name) => (
                "Excluir item",
                format!("Excluir \"{name}\" definitivamente?"),
                true,
            ),
            Confirm::Category(_, name) => (
                "Excluir categoria",
                format!("Excluir a categoria \"{name}\" e todos os itens dela?"),
                true,
            ),
            Confirm::ReplaceAll => (
                "Substituir todos os dados",
                "Todos os itens e categorias atuais serão apagados e substituídos pelo backup. Um backup automático será criado antes.".to_string(),
                true,
            ),
        };

        egui::Window::new(title)
            .id(egui::Id::new("keeper_confirm"))
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new(message).size(12.5).color(theme::TEXT));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let label = if destructive { "Confirmar" } else { "OK" };
                    if ui.add(chip_button(label)).clicked() {
                        decision = Some(true);
                    }
                    if ui.add(ghost("Cancelar")).clicked() {
                        decision = Some(false);
                    }
                });
            });

        match decision {
            Some(true) => match confirm {
                Confirm::Item(id, _) => self.delete_item(&id),
                Confirm::Category(id, _) => {
                    if let Err(err) = self.db.delete_category(&id) {
                        self.toast_err(format!("Erro ao excluir categoria: {err}"));
                    } else {
                        if self.active.as_deref() == Some(id.as_str()) {
                            self.active = None;
                        }
                        self.reload();
                        self.toast("Categoria excluída");
                    }
                }
                Confirm::ReplaceAll => self.apply_import(ImportMode::Replace),
            },
            Some(false) => {}
            None => self.confirm = Some(confirm),
        }
    }

    fn import_window(&mut self, ctx: &egui::Context) {
        let Some(plan) = &self.import_plan else {
            return;
        };
        let mut merge = false;
        let mut replace = false;
        let mut cancel = false;

        let items = plan.items;
        let categories = plan.manifest.categories.len();
        let size = humans(plan.bytes);

        egui::Window::new("Importar backup")
            .id(egui::Id::new("keeper_import"))
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!("{categories} categorias · {items} itens · {size}"))
                        .size(13.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Mesclar adiciona apenas o que ainda não existe. Substituir apaga os dados atuais (um backup automático é feito antes).",
                    )
                    .size(11.0)
                    .color(theme::MUTED),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.add(chip_button("Mesclar")).clicked() {
                        merge = true;
                    }
                    if ui.add(chip_button("Substituir tudo")).clicked() {
                        replace = true;
                    }
                    if ui.add(ghost("Cancelar")).clicked() {
                        cancel = true;
                    }
                });
            });

        if merge {
            self.apply_import(ImportMode::Merge);
        } else if replace {
            self.confirm = Some(Confirm::ReplaceAll);
        } else if cancel {
            self.import_plan = None;
        }
    }

    fn file_dialog_window(&mut self, ctx: &egui::Context) {
        let Some(id) = self.file_dialog.clone() else {
            return;
        };
        let item = self.items.iter().find(|i| i.id == id).cloned();
        let Some(item) = item else {
            self.file_dialog = None;
            return;
        };
        let mut open = true;
        let mut close = false;
        let mut do_open = false;
        let mut do_save = false;
        let mut do_edit = false;
        egui::Window::new("Arquivo")
            .id(egui::Id::new("keeper_file_dialog"))
            .collapsible(false)
            .resizable(false)
            .default_width(360.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(&item.title)
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {}",
                        file_item_name(&item),
                        item.size_label()
                    ))
                    .size(11.0)
                    .color(theme::MUTED),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.add(chip_button("Abrir")).clicked() {
                        do_open = true;
                        close = true;
                    }
                    if ui.add(chip_button("Salvar como…")).clicked() {
                        do_save = true;
                        close = true;
                    }
                    if ui.add(ghost("Renomear")).clicked() {
                        do_edit = true;
                        close = true;
                    }
                    if ui.add(ghost("Fechar")).clicked() {
                        close = true;
                    }
                });
            });
        if !open || close {
            self.file_dialog = None;
        }
        if do_open {
            self.run_action(Action::OpenFile(id.clone()), ctx);
        }
        if do_save {
            self.run_action(Action::SaveFile(id.clone()), ctx);
        }
        if do_edit {
            self.run_action(Action::Edit(id.clone()), ctx);
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut open = true;
        let mut close = false;
        let mut changed = false;

        egui::Window::new("Ajustes")
            .id(egui::Id::new("keeper_settings"))
            .collapsible(false)
            .resizable(false)
            .default_width(420.0)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                changed |= ui
                    .checkbox(&mut self.settings.start_minimized, "Iniciar minimizado na bandeja")
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut self.settings.minimize_to_tray,
                        "Minimizar para a bandeja em vez da barra de tarefas",
                    )
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut self.settings.hide_after_copy,
                        "Ocultar a janela depois de copiar um item",
                    )
                    .changed();

                let mut autostart = platform::autostart_enabled();
                if ui
                    .checkbox(&mut autostart, "Iniciar automaticamente com o Windows")
                    .changed()
                {
                    match platform::set_autostart(autostart) {
                        Ok(()) => {
                            if let Some(tray) = &mut self.tray {
                                tray.set_autostart(autostart);
                            }
                            self.toast(if autostart {
                                "Inicialização automática ativada"
                            } else {
                                "Inicialização automática desativada"
                            });
                        }
                        Err(err) => {
                            autostart = platform::autostart_enabled();
                            if let Some(tray) = &mut self.tray {
                                tray.set_autostart(autostart);
                            }
                            self.toast_err(format!("Erro: {err}"));
                        }
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                ui.label(RichText::new("Dados").size(11.0).color(theme::MUTED));
                ui.label(
                    RichText::new(self.data_dir.display().to_string())
                        .size(11.0)
                        .color(theme::TEXT),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.add(ghost("Abrir pasta")).clicked() {
                        platform::open_in_explorer(&self.data_dir);
                    }
                    if ui.add(outlined("Exportar")).clicked() {
                        self.do_export();
                    }
                    if ui.add(outlined("Importar")).clicked() {
                        self.pick_import();
                    }
                });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Atalho global: Ctrl+Alt+K mostra/oculta · Fechar a janela mantém o Keeper na bandeja",
                    )
                    .size(11.0)
                    .color(theme::MUTED),
                );

                ui.add_space(10.0);
                if ui.add(chip_button("Fechar")).clicked() {
                    close = true;
                }
            });

        if changed {
            self.settings.save(&self.settings_path);
        }
        if close || !open {
            self.settings_open = false;
        }
    }

    fn prompt_windows(&mut self, ctx: &egui::Context) {
        if let Some(buffer) = &mut self.new_category {
            let mut submit = false;
            let mut cancel = false;
            egui::Window::new("Nova categoria")
                .id(egui::Id::new("keeper_new_cat"))
                .collapsible(false)
                .resizable(false)
                .default_width(300.0)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    let response = ui.add(
                        egui::TextEdit::singleline(buffer)
                            .hint_text("Nome da categoria")
                            .desired_width(f32::INFINITY),
                    );
                    if !response.has_focus() {
                        response.request_focus();
                    }
                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        submit = true;
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(chip_button("Criar")).clicked() {
                            submit = true;
                        }
                        if ui.add(ghost("Cancelar")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if submit {
                let name = buffer.clone();
                self.new_category = None;
                self.create_category(&name);
            } else if cancel {
                self.new_category = None;
            }
        }

        if let Some((id, name)) = &mut self.renaming {
            let mut submit = false;
            let mut cancel = false;
            let mut buffer = name.clone();
            egui::Window::new("Renomear categoria")
                .id(egui::Id::new("keeper_rename"))
                .collapsible(false)
                .resizable(false)
                .default_width(300.0)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut buffer)
                            .hint_text("Nome da categoria")
                            .desired_width(f32::INFINITY),
                    );
                    if !response.has_focus() {
                        response.request_focus();
                    }
                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        submit = true;
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(chip_button("Salvar")).clicked() {
                            submit = true;
                        }
                        if ui.add(ghost("Cancelar")).clicked() {
                            cancel = true;
                        }
                    });
                });
            if submit {
                if let Err(err) = self.db.rename_category(id, &buffer) {
                    self.toast_err(format!("Erro ao renomear: {err}"));
                } else {
                    self.reload();
                    self.toast("Categoria renomeada");
                }
                self.renaming = None;
            } else if cancel {
                self.renaming = None;
            } else {
                *name = buffer;
            }
        }
    }
}

fn texture_from_image(ctx: &egui::Context, image: &image::DynamicImage, key: &str) -> egui::TextureHandle {
    let rgba = image.thumbnail(720, 720).to_rgba8();
    let (width, height) = rgba.dimensions();
    let color_image =
        egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba.into_raw());
    ctx.load_texture(format!("img-{key}"), color_image, egui::TextureOptions::LINEAR)
}

fn section_header(ui: &mut egui::Ui, label: &str, count: usize) {
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        ui.label(
            RichText::new(format!("{label} · {count}"))
                .size(10.0)
                .color(theme::MUTED),
        );
    });
    ui.add_space(6.0);
}

fn empty_category(ui: &mut egui::Ui, action: &mut Option<Action>) {
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new("Nada salvo nesta categoria")
                .size(15.0)
                .color(theme::TEXT),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Cole com Ctrl+V, crie um texto ou arraste arquivos para cá.")
                .size(12.0)
                .color(theme::MUTED),
        );
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let width = 340.0;
            ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
            if ui.add(chip_button("+ Texto")).clicked() {
                *action = Some(Action::NewText);
            }
            if ui.add(chip_button("Colar")).clicked() {
                *action = Some(Action::Paste);
            }
            if ui.add(chip_button("+ Tabela")).clicked() {
                *action = Some(Action::NewTable);
            }
        });
    });
}

fn kind_chip(ui: &mut egui::Ui, kind: ItemKind) {
    let (bg, fg) = match kind {
        ItemKind::Text => (theme::ACCENT_SOFT, theme::ACCENT),
        ItemKind::Table => (theme::GREEN_SOFT, theme::GREEN),
        ItemKind::Image => (theme::PIN_SOFT, theme::PIN),
        ItemKind::File => (theme::ACCENT_SOFT, theme::ACCENT),
    };
    let galley = ui.painter().layout_no_wrap(
        kind.label().to_string(),
        egui::FontId::proportional(9.0),
        fg,
    );
    let size = galley.size() + Vec2::new(10.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    ui.painter()
        .galley(rect.min + Vec2::new(5.0, 2.0), galley, fg);
}

#[derive(Clone, Copy)]
enum WinButton {
    Min,
    Max,
    Restore,
    Close,
}

/// Botão da barra de título própria. Os símbolos são desenhados à mão para não
/// depender de glifos da fonte.
fn window_button(ui: &mut egui::Ui, kind: WinButton) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(32.0, 26.0), Sense::click());
    let hovered = response.hovered();
    let close = matches!(kind, WinButton::Close);
    let bg = if hovered && close {
        Color32::from_rgb(0xC4, 0x2B, 0x1C)
    } else if hovered {
        theme::SURFACE_HI
    } else {
        Color32::TRANSPARENT
    };
    let fg = if hovered {
        if close {
            Color32::WHITE
        } else {
            theme::TEXT
        }
    } else {
        theme::MUTED
    };
    let painter = ui.painter();
    if bg != Color32::TRANSPARENT {
        painter.rect_filled(rect, CornerRadius::same(6), bg);
    }
    let stroke = Stroke::new(1.2_f32, fg);
    let c = rect.center();
    match kind {
        WinButton::Min => {
            painter.line_segment(
                [egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)],
                stroke,
            );
        }
        WinButton::Max => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(9.0)),
                CornerRadius::ZERO,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        WinButton::Restore => {
            let back = Rect::from_center_size(c + Vec2::new(2.0, -2.0), Vec2::splat(8.0));
            painter.rect_stroke(back, CornerRadius::ZERO, stroke, egui::StrokeKind::Inside);
            let front = Rect::from_center_size(c + Vec2::new(-1.5, 1.5), Vec2::splat(8.0));
            let cover = if hovered { theme::SURFACE_HI } else { theme::BG };
            painter.rect_filled(front, CornerRadius::ZERO, cover);
            painter.rect_stroke(front, CornerRadius::ZERO, stroke, egui::StrokeKind::Inside);
        }
        WinButton::Close => {
            painter.line_segment(
                [
                    egui::pos2(c.x - 5.0, c.y - 5.0),
                    egui::pos2(c.x + 5.0, c.y + 5.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x - 5.0, c.y + 5.0),
                    egui::pos2(c.x + 5.0, c.y - 5.0),
                ],
                stroke,
            );
        }
    }
    let label = match kind {
        WinButton::Min => "Minimizar",
        WinButton::Max => "Maximizar",
        WinButton::Restore => "Restaurar",
        WinButton::Close => "Fechar",
    };
    response
        .on_hover_cursor(egui::CursorIcon::Default)
        .on_hover_text(label)
}

/// Redimensiona a janela sem borda nativa: nas bordas e cantos da janela o
/// cursor muda e o clique inicia o redimensionamento do sistema.
fn handle_window_edges(ctx: &egui::Context) {
    let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
    if maximized {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let screen = ctx.input(|i| i.screen_rect());
    let edge = 6.0;
    let left = pos.x <= screen.left() + edge;
    let right = pos.x >= screen.right() - edge;
    let top = pos.y <= screen.top() + edge;
    let bottom = pos.y >= screen.bottom() - edge;

    use egui::viewport::ResizeDirection as Dir;
    let (dir, icon) = if left && top {
        (Dir::NorthWest, egui::CursorIcon::ResizeNwSe)
    } else if right && top {
        (Dir::NorthEast, egui::CursorIcon::ResizeNeSw)
    } else if left && bottom {
        (Dir::SouthWest, egui::CursorIcon::ResizeNeSw)
    } else if right && bottom {
        (Dir::SouthEast, egui::CursorIcon::ResizeNwSe)
    } else if left {
        (Dir::West, egui::CursorIcon::ResizeHorizontal)
    } else if right {
        (Dir::East, egui::CursorIcon::ResizeHorizontal)
    } else if top {
        (Dir::North, egui::CursorIcon::ResizeVertical)
    } else if bottom {
        (Dir::South, egui::CursorIcon::ResizeVertical)
    } else {
        return;
    };

    ctx.set_cursor_icon(icon);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
    }
}

fn item_menu(ui: &mut egui::Ui, item: &Item, action: &mut Option<Action>) {
    let edit_label = if item.kind == ItemKind::File {
        "Renomear"
    } else {
        "Editar"
    };
    if ui.button(edit_label).clicked() {
        *action = Some(Action::Edit(item.id.clone()));
        ui.close_menu();
    }
    if ui.button("Duplicar").clicked() {
        *action = Some(Action::Duplicate(item.id.clone()));
        ui.close_menu();
    }
    ui.separator();
    if ui
        .button(RichText::new("Excluir").color(theme::DANGER))
        .clicked()
    {
        *action = Some(Action::Delete(item.id.clone()));
        ui.close_menu();
    }
}

fn item_card(
    ui: &mut egui::Ui,
    item: &Item,
    thumbs: &HashMap<String, egui::TextureHandle>,
    ctx: &egui::Context,
    menu_open: &mut Option<String>,
) -> Option<Action> {
    let mut action: Option<Action> = None;
    let mut star_rect: Option<Rect> = None;
    let mut menu_rect: Option<Rect> = None;

    let fill = if item.pinned { theme::SURFACE_HI } else { theme::SURFACE };
    let stroke = if item.pinned {
        Stroke::new(1.0_f32, Color32::from_rgb(0x3A, 0x33, 0x22))
    } else {
        Stroke::new(1.0_f32, theme::BORDER)
    };

    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(14, 11));

    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    kind_chip(ui, item.kind);
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&item.title)
                                .size(13.5)
                                .strong()
                                .color(theme::TEXT),
                        )
                        .truncate(),
                    );
                });
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                menu_rect = Some(ui.allocate_response(Vec2::new(20.0, 20.0), Sense::hover()).rect);

                let star = if item.pinned { "★" } else { "☆" };
                let star_color = if item.pinned { theme::PIN } else { theme::MUTED };
                let star_btn = ui
                    .add(Button::new(RichText::new(star).size(15.0).color(star_color)).frame(false))
                    .on_hover_text(if item.pinned { "Desafixar" } else { "Fixar no topo" });
                star_rect = Some(star_btn.rect);
            });
        });

        ui.add_space(4.0);

        ui.horizontal_top(|ui| {
            if let Some(texture) = thumbs.get(&item.id) {
                let size = texture.size_vec2();
                let scale = (44.0 / size.x).min(44.0 / size.y);
                ui.add(egui::Image::new(egui::load::SizedTexture::new(
                    texture.id(),
                    size * scale,
                )));
                ui.add_space(2.0);
            }
            ui.vertical(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(item.preview()).size(11.5).color(theme::MUTED),
                    )
                    .truncate(),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!(
                        "{}  ·  {}{}",
                        fmt_datetime(item.created_at),
                        item.size_label(),
                        if item.is_large() { "  ·  grande" } else { "" }
                    ))
                    .size(10.0)
                    .color(if item.is_large() { theme::PIN } else { theme::MUTED }),
                );
            });
        });
    });

    let response = inner.response.interact(Sense::click());
    let hover_text = if item.kind == ItemKind::File {
        "Clique para abrir/salvar · duplo clique para opções · botão direito para renomear ou excluir"
    } else {
        "Clique para copiar · duplo clique para editar · clique direito para excluir"
    };
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(hover_text);
    response
        .clone()
        .context_menu(|ui| item_menu(ui, item, &mut action));

    // Botão de opções: registrado depois do cartão para receber o clique,
    // já que a área clicável do cartão cobre os widgets desenhados antes.
    // Os três pontinhos são desenhados à mão para não depender de glifos.
    let mut menu_just_opened = false;
    if let Some(rect) = menu_rect {
        let menu_btn = ui
            .interact(
                rect,
                ui.id().with(("keeper_item_options", item.id.as_str())),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Opções do item (editar, duplicar, excluir)");
        let open = menu_open.as_deref() == Some(item.id.as_str());
        if menu_btn.hovered() || open {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(6), theme::SURFACE_HI);
        }
        let dot_color = if menu_btn.hovered() || open {
            theme::TEXT
        } else {
            theme::MUTED
        };
        for step in -1..=1 {
            let dot = rect.center() + Vec2::new(step as f32 * 4.5, 0.0);
            ui.painter().circle_filled(dot, 1.5, dot_color);
        }
        if menu_btn.clicked() {
            menu_just_opened = true;
            *menu_open = if open {
                None
            } else {
                Some(item.id.clone())
            };
        }
    }

    if menu_open.as_deref() == Some(item.id.as_str()) {
        if let Some(rect) = menu_rect {
            let pos = egui::pos2(rect.right() - 158.0, rect.bottom() + 4.0);
            let area = egui::Area::new(egui::Id::new(("keeper_item_menu", item.id.as_str())))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(theme::SURFACE_HI)
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(6, 6))
                        .show(ui, |ui| {
                            ui.set_min_width(146.0);
                            item_menu(ui, item, &mut action);
                        });
                });
            let press_pos = ctx.input(|i| i.pointer.interact_pos());
            let on_menu = press_pos
                .map(|p| area.response.rect.contains(p))
                .unwrap_or(false);
            let on_button = press_pos
                .zip(menu_rect)
                .map(|(p, r)| r.contains(p))
                .unwrap_or(false);
            let outside = ctx.input(|i| i.pointer.any_pressed()) && !on_menu && !on_button;
            let escaped = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            // No mesmo frame em que o botão foi clicado o ponteiro ainda está
            // sobre ele: só fechamos a partir do frame seguinte.
            if (!menu_just_opened && outside) || escaped || action.is_some() {
                *menu_open = None;
            }
        }
    }

    let pointer_pos = response.interact_pointer_pos();
    let on_star = pointer_pos
        .zip(star_rect)
        .map(|(p, r)| r.contains(p))
        .unwrap_or(false);
    let on_menu = pointer_pos
        .zip(menu_rect)
        .map(|(p, r)| r.contains(p))
        .unwrap_or(false);

    if response.double_clicked() {
        if on_menu {
            // O botão de opções cuida do clique.
        } else if on_star {
            action = Some(Action::Pin(item.id.clone(), !item.pinned));
        } else if item.kind == ItemKind::File {
            action = Some(Action::FileOptions(item.id.clone()));
        } else {
            action = Some(Action::Edit(item.id.clone()));
        }
    } else if response.clicked() {
        if on_menu {
            // O botão de opções cuida do clique.
        } else if on_star {
            action = Some(Action::Pin(item.id.clone(), !item.pinned));
        } else if action.is_none() {
            if item.kind == ItemKind::File {
                action = Some(Action::FileOptions(item.id.clone()));
            } else {
                action = Some(Action::Copy(item.id.clone()));
            }
        }
    }

    action
}

fn table_editor(ui: &mut egui::Ui, table: &mut TableData) {
    table.normalize();
    let mut remove_row: Option<usize> = None;
    let mut remove_col: Option<usize> = None;

    egui::ScrollArea::both()
        .max_height(320.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("keeper_table_grid")
                .num_columns(table.cols.len() + 2)
                .spacing([4.0, 4.0])
                .show(ui, |ui| {
                    for column in table.cols.iter_mut() {
                        ui.add(egui::TextEdit::singleline(column).desired_width(96.0));
                    }
                    if ui.small_button("−").on_hover_text("Remover última coluna").clicked() {
                        remove_col = Some(table.cols.len().saturating_sub(1));
                    }
                    ui.label("");
                    ui.end_row();

                    for (row_index, row) in table.rows.iter_mut().enumerate() {
                        for cell in row.iter_mut() {
                            ui.add(egui::TextEdit::singleline(cell).desired_width(96.0));
                        }
                        if ui.small_button("−").on_hover_text("Remover linha").clicked() {
                            remove_row = Some(row_index);
                        }
                        ui.label("");
                        ui.end_row();
                    }
                });
        });

    if let Some(index) = remove_row {
        table.remove_row(index);
    }
    if let Some(index) = remove_col {
        table.remove_col(index);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.add(chip_button("+ Linha")).clicked() {
            table.add_row();
        }
        if ui.add(chip_button("+ Coluna")).clicked() {
            table.add_col();
        }
        ui.label(
            RichText::new(format!(
                "{} linhas × {} colunas · copiada como TSV",
                table.rows.len(),
                table.cols.len()
            ))
            .size(10.5)
            .color(theme::MUTED),
        );
    });
}

fn humans(bytes: u64) -> String {
    let value = bytes as f64;
    if value < 1024.0 {
        format!("{bytes} B")
    } else if value < 1024.0 * 1024.0 {
        format!("{:.1} KB", value / 1024.0).replace('.', ",")
    } else {
        format!("{:.1} MB", value / (1024.0 * 1024.0)).replace('.', ",")
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.first_frame {
            self.first_frame = false;
            if self.settings.start_minimized {
                self.hide_window(ctx);
            }
        }

        self.handle_platform(ctx);
        self.handle_dropped_files(ctx);

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.editor = None;
            self.import_plan = None;
            self.settings_open = false;
            self.confirm = None;
            self.new_category = None;
            self.renaming = None;
        }

        let clipboard_shortcut = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::V))
            && self.editor.is_none()
            && ctx.memory(|m| m.focused().is_none());
        if clipboard_shortcut {
            self.paste_clipboard();
        }

        self.top_bar(ctx);
        self.list_panel(ctx);
        if !self.hidden {
            handle_window_edges(ctx);
        }

        self.editor_window(ctx);
        self.confirm_window(ctx);
        self.import_window(ctx);
        self.file_dialog_window(ctx);
        self.settings_window(ctx);
        self.prompt_windows(ctx);

        if let Some((message, is_error, at)) = &self.toast {
            theme::toast(
                ctx,
                message,
                if *is_error { theme::DANGER } else { theme::GREEN },
            );
            if at.elapsed() > theme::TOAST_TIME {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(160));
            }
        }

        if self.settings.minimize_to_tray
            && !self.hidden
            && ctx.input(|i| i.viewport().minimized == Some(true))
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            self.hide_window(ctx);
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_window(ctx);
        }

        if self.hidden {
            ctx.request_repaint_after(Duration::from_millis(220));
        }
    }
}
