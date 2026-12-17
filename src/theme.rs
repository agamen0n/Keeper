use std::sync::Arc;
use std::time::Duration;

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, TextStyle,
    Visuals,
};

pub const BG: Color32 = Color32::from_rgb(0x14, 0x15, 0x18);
pub const SURFACE: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x22);
pub const SURFACE_HI: Color32 = Color32::from_rgb(0x22, 0x25, 0x2B);
pub const BORDER: Color32 = Color32::from_rgb(0x26, 0x2A, 0x31);
pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE8, 0xEC);
pub const MUTED: Color32 = Color32::from_rgb(0x8B, 0x91, 0x9C);
pub const ACCENT: Color32 = Color32::from_rgb(0x6E, 0x8B, 0xFF);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x24, 0x29, 0x3A);
pub const PIN: Color32 = Color32::from_rgb(0xE0, 0xA9, 0x4A);
pub const PIN_SOFT: Color32 = Color32::from_rgb(0x2C, 0x25, 0x18);
pub const GREEN: Color32 = Color32::from_rgb(0x74, 0xC6, 0x9D);
pub const GREEN_SOFT: Color32 = Color32::from_rgb(0x1E, 0x2A, 0x24);
pub const DANGER: Color32 = Color32::from_rgb(0xE5, 0x68, 0x6A);

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    for (name, path) in [
        ("Segoe UI", "C:/Windows/Fonts/segoeui.ttf"),
        ("Segoe UI Semibold", "C:/Windows/Fonts/seguisb.ttf"),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
                list.push(name.to_owned());
            }
        }
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.interact_size.y = 28.0;
    style.animation_time = 0.12;

    style.text_styles = [
        (TextStyle::Heading, FontId::new(19.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
    ]
    .into();

    style.visuals = dark_visuals();
    // Force dark mode for both theme slots: eframe may switch the theme to the
    // system (light) theme after this runs, which would leave popup windows
    // with the default light style and invisible white text.
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
}

fn dark_visuals() -> Visuals {
    let mut v = Visuals::dark();
    v.dark_mode = true;
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = Color32::from_rgb(0x10, 0x11, 0x14);
    v.faint_bg_color = SURFACE_HI;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.override_text_color = None;
    v.selection.bg_fill = Color32::from_rgb(0x2E, 0x3A, 0x6E);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };

    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.noninteractive.weak_bg_fill = SURFACE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    v.widgets.inactive.bg_fill = SURFACE_HI;
    v.widgets.inactive.weak_bg_fill = SURFACE_HI;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = CornerRadius::same(8);

    v.widgets.hovered.bg_fill = Color32::from_rgb(0x2B, 0x30, 0x39);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2B, 0x30, 0x39);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x3A, 0x41, 0x4D));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.corner_radius = CornerRadius::same(8);

    v.widgets.active.bg_fill = Color32::from_rgb(0x34, 0x3A, 0x46);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0x34, 0x3A, 0x46);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.corner_radius = CornerRadius::same(8);

    v
}

/// Draws the pill used for category tabs. Returns the interaction response.
pub fn tab(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let color = if active { TEXT } else { MUTED };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::new(13.0, FontFamily::Proportional), color);
    let size = egui::vec2(galley.size().x + 26.0, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());

    if ui.is_rect_visible(rect) {
        let bg = if active {
            SURFACE_HI
        } else if response.hovered() {
            SURFACE
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
        }
        if active {
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
            let underline = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 9.0, rect.bottom() - 2.0),
                egui::pos2(rect.right() - 9.0, rect.bottom() - 0.5),
            );
            ui.painter().rect_filled(underline, CornerRadius::same(1), ACCENT);
        }
        ui.painter().galley(
            egui::pos2(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            color,
        );
    }

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn toast(ctx: &egui::Context, text: &str, accent: Color32) {
    let painter_ctx = ctx.clone();
    egui::Area::new(egui::Id::new("keeper-toast"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -18.0))
        .order(egui::Order::Foreground)
        .show(&painter_ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x24, 0x27, 0x2E))
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(14, 8))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 6],
                    blur: 18,
                    spread: 0,
                    color: Color32::from_black_alpha(120),
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("●").size(9.0).color(accent));
                        ui.label(egui::RichText::new(text).size(12.5).color(TEXT));
                    });
                });
        });
}

pub const TOAST_TIME: Duration = Duration::from_millis(1900);
