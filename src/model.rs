use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    Text,
    Table,
    Image,
    File,
}

impl ItemKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ItemKind::Text => "text",
            ItemKind::Table => "table",
            ItemKind::Image => "image",
            ItemKind::File => "file",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "table" => ItemKind::Table,
            "image" => ItemKind::Image,
            "file" => ItemKind::File,
            _ => ItemKind::Text,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ItemKind::Text => "TEXTO",
            ItemKind::Table => "TABELA",
            ItemKind::Image => "IMAGEM",
            ItemKind::File => "ARQUIVO",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TableData {
    pub cols: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl TableData {
    pub fn new_default() -> Self {
        Self {
            cols: vec!["Coluna 1".into(), "Coluna 2".into()],
            rows: vec![
                vec![String::new(), String::new()],
                vec![String::new(), String::new()],
                vec![String::new(), String::new()],
            ],
        }
    }

    pub fn cols_len(&self) -> usize {
        self.cols.len().max(1)
    }

    pub fn normalize(&mut self) {
        if self.cols.is_empty() {
            self.cols.push("Coluna 1".into());
        }
        for row in &mut self.rows {
            while row.len() < self.cols.len() {
                row.push(String::new());
            }
            row.truncate(self.cols.len());
        }
    }

    pub fn add_row(&mut self) {
        self.rows.push(vec![String::new(); self.cols_len()]);
    }

    pub fn add_col(&mut self) {
        self.cols.push(format!("Coluna {}", self.cols.len() + 1));
        for row in &mut self.rows {
            row.push(String::new());
        }
    }

    pub fn remove_row(&mut self, idx: usize) {
        if idx < self.rows.len() && self.rows.len() > 1 {
            self.rows.remove(idx);
        }
    }

    pub fn remove_col(&mut self, idx: usize) {
        if idx < self.cols.len() && self.cols.len() > 1 {
            self.cols.remove(idx);
            for row in &mut self.rows {
                if idx < row.len() {
                    row.remove(idx);
                }
            }
        }
    }

    pub fn to_tsv(&self) -> String {
        let mut out = String::new();
        for row in &self.rows {
            let line: Vec<&str> = row.iter().map(|c| c.as_str()).collect();
            out.push_str(&line.join("\t"));
            out.push('\n');
        }
        out
    }

    pub fn from_delimited(text: &str, delim: char) -> Self {
        let mut rows: Vec<Vec<String>> = Vec::new();
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            rows.push(line.split(delim).map(|c| c.trim().to_string()).collect());
        }
        let width = rows.iter().map(|r| r.len()).max().unwrap_or(0).max(1);
        let cols = (1..=width).map(|i| format!("Coluna {i}")).collect();
        for row in &mut rows {
            while row.len() < width {
                row.push(String::new());
            }
        }
        if rows.is_empty() {
            rows.push(vec![String::new(); width]);
        }
        Self { cols, rows }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".into())
    }

    pub fn from_json(text: &str) -> Self {
        let mut data: Self = serde_json::from_str(text).unwrap_or_default();
        data.normalize();
        data
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub category_id: String,
    pub kind: ItemKind,
    pub title: String,
    pub file_name: String,
    pub content: String,
    pub blob: Option<Vec<u8>>,
    pub size_bytes: i64,
    pub created_at: i64,
    pub pinned: bool,
    pub pinned_at: Option<i64>,
    pub img_w: u32,
    pub img_h: u32,
}

impl Item {
    pub fn table(&self) -> TableData {
        TableData::from_json(&self.content)
    }

    pub fn preview(&self) -> String {
        match self.kind {
            ItemKind::Text => {
                let text = self.content.split_whitespace().collect::<Vec<_>>().join(" ");
                if text.is_empty() {
                    "(vazio)".to_string()
                } else {
                    text
                }
            }
            ItemKind::Table => {
                let table = self.table();
                let header: Vec<String> = table.cols.clone();
                format!(
                    "{} linhas × {} colunas — {}",
                    table.rows.len(),
                    table.cols.len(),
                    header.join(" · ")
                )
            }
            ItemKind::Image => format!("{}×{} px", self.img_w, self.img_h),
            ItemKind::File => {
                let name = if self.file_name.trim().is_empty() {
                    self.title.as_str()
                } else {
                    self.file_name.as_str()
                };
                let ext = std::path::Path::new(name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                let label = if ext.is_empty() {
                    "Arquivo".to_string()
                } else {
                    format!("Arquivo .{}", ext.to_uppercase())
                };
                if self.file_name.trim().is_empty() || self.title == self.file_name {
                    label
                } else {
                    format!("{label} · {}", self.file_name)
                }
            }
        }
    }

    pub fn size_label(&self) -> String {
        let bytes = self.size_bytes.max(0) as f64;
        if bytes < 1024.0 {
            format!("{} B", bytes as i64)
        } else if bytes < 1024.0 * 1024.0 {
            format!("{} KB", fmt_decimal(bytes / 1024.0))
        } else {
            format!("{} MB", fmt_decimal(bytes / (1024.0 * 1024.0)))
        }
    }

    pub fn is_large(&self) -> bool {
        self.size_bytes > 2 * 1024 * 1024
    }
}

fn fmt_decimal(value: f64) -> String {
    format!("{value:.1}").replace('.', ",")
}

pub fn fmt_datetime(ts: i64) -> String {
    use chrono::{Local, TimeZone};
    match Local.timestamp_opt(ts, 0).single() {
        Some(dt) => dt.format("%d/%m/%Y · %H:%M").to_string(),
        None => String::from("—"),
    }
}

pub fn now_ts() -> i64 {
    chrono::Utc::now().timestamp()
}

pub fn default_title(kind: ItemKind, content: &str, table: &TableData) -> String {
    match kind {
        ItemKind::Text => {
            let first = content
                .lines()
                .map(|l| l.trim())
                .find(|l| !l.is_empty())
                .unwrap_or("");
            if first.is_empty() {
                "Texto sem título".to_string()
            } else if first.chars().count() > 64 {
                let cut: String = first.chars().take(64).collect();
                format!("{cut}…")
            } else {
                first.to_string()
            }
        }
        ItemKind::Table => format!("Tabela {}×{}", table.rows.len(), table.cols.len()),
        ItemKind::Image => "Imagem".to_string(),
        ItemKind::File => "Arquivo".to_string(),
    }
}
