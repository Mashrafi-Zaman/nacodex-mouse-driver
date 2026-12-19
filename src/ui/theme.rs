use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

use crate::assets::{FONT_ROBOTO_BOLD, FONT_ROBOTO_MEDIUM, FONT_ROBOTO_REGULAR};

// Material 3 Expressive Dark Tonal Palette (Coral-Orange Seed #FF5A26)
pub const SURFACE: Color32 = Color32::from_rgb(17, 18, 23);
pub const SURFACE_CONTAINER_LOW: Color32 = Color32::from_rgb(24, 26, 33);
pub const SURFACE_CONTAINER: Color32 = Color32::from_rgb(31, 34, 44);
pub const SURFACE_CONTAINER_HIGH: Color32 = Color32::from_rgb(41, 44, 56);
pub const SURFACE_CONTAINER_HIGHEST: Color32 = Color32::from_rgb(53, 57, 72);

pub const PRIMARY: Color32 = Color32::from_rgb(255, 92, 40);
pub const PRIMARY_CONTAINER: Color32 = Color32::from_rgb(84, 33, 18);
pub const ON_PRIMARY_CONTAINER: Color32 = Color32::from_rgb(255, 218, 206);
pub const SECONDARY_CONTAINER: Color32 = Color32::from_rgb(53, 56, 72);
pub const ON_SECONDARY_CONTAINER: Color32 = Color32::from_rgb(228, 230, 242);

pub const OUTLINE: Color32 = Color32::from_rgb(140, 144, 162);
pub const OUTLINE_VARIANT: Color32 = Color32::from_rgb(63, 67, 84);

pub const ON_SURFACE: Color32 = Color32::from_rgb(241, 242, 247);
pub const ON_SURFACE_VARIANT: Color32 = Color32::from_rgb(178, 182, 198);

pub const SUCCESS: Color32 = Color32::from_rgb(52, 211, 153);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
pub const ERROR_CONTAINER: Color32 = Color32::from_rgb(92, 26, 26);
pub const ON_ERROR_CONTAINER: Color32 = Color32::from_rgb(255, 218, 214);

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn font_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

pub fn font_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn display_text(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font_bold(size)).color(color)
}

pub fn medium_text(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font_medium(size)).color(color)
}

pub fn body_text(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font_regular(size)).color(color)
}

pub fn apply_material_expressive_theme(ctx: &egui::Context) {
    // Install Roboto Regular, Medium, and Bold fonts
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "roboto_regular".to_owned(),
        FontData::from_static(FONT_ROBOTO_REGULAR),
    );
    fonts.font_data.insert(
        "roboto_medium".to_owned(),
        FontData::from_static(FONT_ROBOTO_MEDIUM),
    );
    fonts.font_data.insert(
        "roboto_bold".to_owned(),
        FontData::from_static(FONT_ROBOTO_BOLD),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "roboto_regular".to_owned());
    fonts
        .families
        .insert(FontFamily::Name("medium".into()), vec!["roboto_medium".to_owned(), "roboto_regular".to_owned()]);
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), vec!["roboto_bold".to_owned(), "roboto_medium".to_owned()]);

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.interaction.selectable_labels = false;
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(16.0, 9.0);
    style.spacing.window_margin = egui::Margin::same(24.0);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = SURFACE;
    visuals.window_fill = SURFACE_CONTAINER;
    visuals.extreme_bg_color = SURFACE_CONTAINER_LOW;
    visuals.faint_bg_color = SURFACE_CONTAINER;
    visuals.window_rounding = Rounding::same(24.0);
    visuals.window_stroke = Stroke::new(1.0_f32, OUTLINE_VARIANT);
    visuals.widgets.noninteractive.bg_fill = SURFACE_CONTAINER;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, ON_SURFACE);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, OUTLINE_VARIANT);
    visuals.widgets.inactive.bg_fill = SURFACE_CONTAINER_HIGH;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, ON_SURFACE);
    visuals.widgets.inactive.rounding = Rounding::same(14.0);
    visuals.widgets.hovered.bg_fill = SURFACE_CONTAINER_HIGHEST;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, ON_SURFACE);
    visuals.widgets.hovered.rounding = Rounding::same(14.0);
    visuals.widgets.active.bg_fill = PRIMARY;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.selection.bg_fill = PRIMARY;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn m3_card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(SURFACE_CONTAINER)
        .rounding(Rounding::same(22.0))
        .inner_margin(egui::Margin::same(22.0))
}

pub struct ClickButton<'a>(pub egui::Button<'a>);

impl egui::Widget for ClickButton<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let resp = self.0.ui(ui);
        hand_on_hover(&resp);
        resp
    }
}

pub fn hand_on_hover(resp: &egui::Response) {
    if resp.hovered() && resp.enabled() {
        resp.ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

pub fn m3_filled_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    ClickButton(
        egui::Button::new(medium_text(label, 14.0, Color32::WHITE))
            .fill(PRIMARY)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_tonal_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, ON_PRIMARY_CONTAINER))
            .fill(PRIMARY_CONTAINER)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_secondary_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, ON_SECONDARY_CONTAINER))
            .fill(SECONDARY_CONTAINER)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_outlined_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, ON_SURFACE))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, OUTLINE_VARIANT))
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_danger_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, ON_ERROR_CONTAINER))
            .fill(ERROR_CONTAINER)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

/// M3 Expressive Connected / Morphing Segmented Pill Button
pub fn m3_segmented_pill(ui: &mut egui::Ui, selected: bool, label: &str, min_w: f32) -> bool {
    let fill = if selected {
        PRIMARY_CONTAINER
    } else {
        SURFACE_CONTAINER_HIGH
    };
    let text_col = if selected {
        ON_PRIMARY_CONTAINER
    } else {
        ON_SURFACE_VARIANT
    };
    let rounding = if selected {
        Rounding::same(18.0)
    } else {
        Rounding::same(10.0)
    };
    let stroke = if selected {
        Stroke::new(1.0_f32, PRIMARY)
    } else {
        Stroke::NONE
    };
    let resp = ui.add(
        egui::Button::new(medium_text(label, 13.5, text_col))
            .fill(fill)
            .stroke(stroke)
            .rounding(rounding)
            .min_size(Vec2::new(min_w, 36.0)),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Iconic Material 3 Switch (52x32 track, morphing thumb)
pub fn m3_switch(ui: &mut egui::Ui, checked: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(52.0, 30.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *checked = !*checked;
    }

    let (track_fill, track_stroke, thumb_fill, thumb_r, thumb_x) = if *checked {
        (
            PRIMARY,
            Stroke::NONE,
            Color32::WHITE,
            11.0,
            rect.right() - 15.0,
        )
    } else {
        (
            SURFACE_CONTAINER_HIGHEST,
            Stroke::new(1.5_f32, OUTLINE),
            OUTLINE,
            8.0,
            rect.left() + 15.0,
        )
    };

    ui.painter()
        .rect(rect, Rounding::same(15.0), track_fill, track_stroke);
    ui.painter()
        .circle_filled(Pos2::new(thumb_x, rect.center().y), thumb_r, thumb_fill);

    resp.clicked()
}

/// Iconic Material 3 Expressive Chunky Slider (14px rounded track + pill handle)
pub fn m3_chunky_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    accent: Color32,
) -> (bool, bool) {
    let (area, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click_and_drag());
    let track_h = 14.0;
    let track_rect = Rect::from_center_size(area.center(), Vec2::new(width, track_h));
    let span = (max - min).max(1.0);
    let frac = ((*value - min) / span).clamp(0.0, 1.0);
    let handle_x = (track_rect.left() + frac * width)
        .clamp(track_rect.left() + 4.0, track_rect.right() - 4.0);

    // Active left segment (with 5px gap before handle)
    let active_right = (handle_x - 5.0).max(track_rect.left());
    if active_right > track_rect.left() + 2.0 {
        let active_rect = Rect::from_min_max(
            track_rect.min,
            Pos2::new(active_right, track_rect.bottom()),
        );
        ui.painter().rect_filled(active_rect, Rounding::same(7.0), accent);
    }

    // Inactive right segment (with 5px gap after handle)
    let inactive_left = (handle_x + 5.0).min(track_rect.right());
    if track_rect.right() > inactive_left + 2.0 {
        let inactive_rect = Rect::from_min_max(
            Pos2::new(inactive_left, track_rect.top()),
            track_rect.max,
        );
        ui.painter()
            .rect_filled(inactive_rect, Rounding::same(7.0), SURFACE_CONTAINER_HIGHEST);
        // M3 end stop dot
        ui.painter().circle_filled(
            Pos2::new(track_rect.right() - 6.0, track_rect.center().y),
            2.2,
            accent,
        );
    }

    // M3 vertical pill handle
    let handle_rect = Rect::from_center_size(
        Pos2::new(handle_x, track_rect.center().y),
        Vec2::new(6.0, 28.0),
    );
    ui.painter()
        .rect_filled(handle_rect, Rounding::same(3.0), accent);

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_rect.left()) / width).clamp(0.0, 1.0);
            let raw = min + t * span;
            let snapped = ((raw / step).round() * step).clamp(min, max);
            if (*value - snapped).abs() > f32::EPSILON {
                *value = snapped;
                changed = true;
            }
        }
    }
    let committed = resp.drag_stopped() || resp.clicked();
    (changed, committed)
}

pub fn m3_section_card(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    m3_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(medium_text(title, 15.5, ON_SURFACE));
        ui.add_space(4.0);
        ui.label(body_text(description, 13.0, ON_SURFACE_VARIANT));
        ui.add_space(18.0);
        body(ui);
    });
}

pub fn child_ui(ui: &mut egui::Ui, rect: egui::Rect, body: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), body);
}
