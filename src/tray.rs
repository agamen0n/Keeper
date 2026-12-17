use std::sync::Mutex;

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug)]
pub enum TrayIncoming {
    Menu(MenuEvent),
    Icon(TrayIconEvent),
}

static TRAY_EVENT_QUEUE: Mutex<Vec<TrayIncoming>> = Mutex::new(Vec::new());

pub fn install_handlers() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    MenuEvent::set_event_handler(Some(|event: MenuEvent| {
        let is_quit = QUIT_ITEM_ID
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .map(|id| id == event.id)
            .unwrap_or(false);
        if let Ok(mut queue) = TRAY_EVENT_QUEUE.lock() {
            queue.push(TrayIncoming::Menu(event));
        }
        if is_quit {
            std::process::exit(0);
        }
        crate::platform::show_window_now();
        crate::platform::notify_ctx();
    }));
    TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
        let show = matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        );
        if let Ok(mut queue) = TRAY_EVENT_QUEUE.lock() {
            queue.push(TrayIncoming::Icon(event));
        }
        if show {
            crate::platform::show_window_now();
        }
        crate::platform::notify_ctx();
    }));
}

/// Stores the id of the "Sair" menu item so the tray icon handler can quit directly.
pub static QUIT_ITEM_ID: Mutex<Option<tray_icon::menu::MenuId>> = Mutex::new(None);

pub enum TrayAction {
    Open,
    Export,
    Import,
    Quit,
    ToggleAutostart(bool),
    SelectCategory(String),
}

pub struct Tray {
    _icon: TrayIcon,
    open: MenuItem,
    export: MenuItem,
    import: MenuItem,
    quit: MenuItem,
    autostart: CheckMenuItem,
    cat_menu: Submenu,
    cats: Vec<(String, String, MenuItem)>,
}

pub fn icon() -> Option<Icon> {
    let bytes: &[u8] = include_bytes!("../assets/icon.jpg");
    let decoded = image::load_from_memory(bytes).ok()?;
    let rgba = decoded
        .resize_exact(32, 32, image::imageops::FilterType::Triangle)
        .to_rgba8();
    let (width, height) = rgba.dimensions();
    Icon::from_rgba(rgba.into_raw(), width, height).ok()
}

impl Tray {
    pub fn new(categories: &[(String, String)], autostart: bool) -> Result<Self, String> {
        let menu = Menu::new();

        let open = MenuItem::new("Abrir Keeper", true, None);
        let cat_menu = Submenu::new("Categorias", true);
        let export = MenuItem::new("Exportar…", true, None);
        let import = MenuItem::new("Importar…", true, None);
        let autostart_item = CheckMenuItem::new("Iniciar com o Windows", true, autostart, None);
        let quit = MenuItem::new("Sair", true, None);

        menu.append_items(&[
            &open,
            &PredefinedMenuItem::separator(),
            &cat_menu,
            &PredefinedMenuItem::separator(),
            &export,
            &import,
            &PredefinedMenuItem::separator(),
            &autostart_item,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .map_err(|e| e.to_string())?;

        install_handlers();

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Keeper — clique para abrir")
            .with_icon(icon().ok_or_else(|| "ícone da bandeja indisponível".to_string())?)
            .build()
            .map_err(|e| e.to_string())?;

        if let Ok(mut guard) = QUIT_ITEM_ID.lock() {
            *guard = Some(quit.id().clone());
        }

        let mut tray = Tray {
            _icon: tray_icon,
            open,
            export,
            import,
            quit,
            autostart: autostart_item,
            cat_menu,
            cats: Vec::new(),
        };
        tray.sync_categories(categories);
        Ok(tray)
    }

    pub fn set_autostart(&mut self, enabled: bool) {
        self.autostart.set_checked(enabled);
    }

    pub fn sync_categories(&mut self, categories: &[(String, String)]) {
        let cat_menu = &self.cat_menu;
        self.cats.retain(|(id, _, item)| {
            if categories.iter().any(|(cid, _)| cid == id) {
                true
            } else {
                let _ = cat_menu.remove(item);
                false
            }
        });

        for (id, name) in categories {
            if let Some((_, existing_name, item)) = self.cats.iter_mut().find(|(cid, _, _)| cid == id) {
                if existing_name != name {
                    item.set_text(name.clone());
                    *existing_name = name.clone();
                }
            } else {
                let item = MenuItem::new(name.clone(), true, None);
                let _ = self.cat_menu.append(&item);
                self.cats.push((id.clone(), name.clone(), item));
            }
        }
    }

    pub fn poll(&self) -> Option<TrayAction> {
        loop {
            let event = {
                let mut queue = TRAY_EVENT_QUEUE.lock().ok()?;
                if queue.is_empty() {
                    return None;
                }
                queue.remove(0)
            };
            match event {
                TrayIncoming::Menu(event) => {
                    if event.id == *self.open.id() {
                        return Some(TrayAction::Open);
                    }
                    if event.id == *self.export.id() {
                        return Some(TrayAction::Export);
                    }
                    if event.id == *self.import.id() {
                        return Some(TrayAction::Import);
                    }
                    if event.id == *self.quit.id() {
                        return Some(TrayAction::Quit);
                    }
                    if event.id == *self.autostart.id() {
                        return Some(TrayAction::ToggleAutostart(self.autostart.is_checked()));
                    }
                    if let Some((id, _, _)) =
                        self.cats.iter().find(|(_, _, item)| *item.id() == event.id)
                    {
                        return Some(TrayAction::SelectCategory(id.clone()));
                    }
                }
                TrayIncoming::Icon(event) => {
                    match event {
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                        | TrayIconEvent::DoubleClick {
                            button: MouseButton::Left,
                            ..
                        } => {
                            return Some(TrayAction::Open);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
