#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod app;
mod clipboard;
mod db;
mod model;
mod platform;
mod settings;
mod theme;
mod transfer;
mod tray;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> eframe::Result<()> {
    if !platform::acquire_single_instance() {
        return Ok(());
    }

    let (data_dir, fallback) = platform::data_dir();
    // Preserve user data across updates/relocations: migrate from any known location.
    platform::migrate_data(&data_dir);
    let settings_path = data_dir.join("settings.json");
    let settings = settings::Settings::load(&settings_path);

    let database = match db::Db::open(&data_dir.join("keeper.db")) {
        Ok(database) => database,
        Err(err) => {
            eprintln!("Keeper: falha ao abrir o banco de dados: {err}");
            return Ok(());
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Keeper")
            .with_inner_size([980.0, 660.0])
            .with_min_inner_size([700.0, 460.0])
            // Barra de título própria: sem a barra nativa do Windows. Arrastar,
            // minimizar, maximizar, fechar e redimensionar são feitos pelo app.
            .with_decorations(false)
            .with_resizable(true)
            .with_icon(app::load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Keeper",
        options,
        Box::new(move |cc| {
            let app = app::App::new(cc, database, settings, settings_path, data_dir, fallback)
                .map_err(|err| -> Box<dyn std::error::Error + Send + Sync> { err.into() })?;
            Ok(Box::new(app))
        }),
    )
}
