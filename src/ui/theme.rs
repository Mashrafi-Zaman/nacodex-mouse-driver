use std::sync::atomic::{AtomicBool, Ordering};

use egui::{
    Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, RichText, Rounding, Sense,
    Stroke, Vec2,
};

use crate::assets::{
    FONT_ROBOTO_BOLD, FONT_ROBOTO_MEDIUM, FONT_ROBOTO_REGULAR, LOGO_DARK_PNG, LOGO_HQ_NATURAL_SIZE,
    LOGO_LIGHT_PNG,
};
use crate::storage::ThemeMode;

static IS_DARK: AtomicBool = AtomicBool::new(true);
static STYLE_INITIALIZED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub surface: Color32,
    pub surface_gradient_end: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub error_container: Color32,
    pub overlay_scrim: Color32,
    pub card_shadow: Color32,
    pub showcase_bg: Color32,
}

pub const DARK_PALETTE: Palette = Palette {
    is_dark: true,
    surface: Color32::from_rgb(16, 18, 24),
    surface_gradient_end: Color32::from_rgb(22, 25, 34),
    surface_container_low: Color32::from_rgb(22, 25, 34),
    surface_container: Color32::from_rgb(28, 32, 43),
    surface_container_high: Color32::from_rgb(38, 43, 58),
    surface_container_highest: Color32::from_rgb(51, 58, 77),
    primary: Color32::from_rgb(79, 140, 255),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(30, 53, 94),
    on_primary_container: Color32::from_rgb(214, 229, 255),
    secondary_container: Color32::from_rgb(46, 52, 68),
    on_secondary_container: Color32::from_rgb(230, 234, 244),
    outline: Color32::from_rgb(122, 130, 152),
    outline_variant: Color32::from_rgb(49, 55, 74),
    on_surface: Color32::from_rgb(240, 243, 249),
    on_surface_variant: Color32::from_rgb(168, 176, 196),
    success: Color32::from_rgb(52, 211, 153),
    danger: Color32::from_rgb(248, 113, 113),
    error_container: Color32::from_rgb(96, 30, 36),
    overlay_scrim: Color32::from_rgba_premultiplied(11, 13, 18, 246),
    card_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 52),
    showcase_bg: Color32::from_rgb(21, 24, 33),
};

pub const LIGHT_PALETTE: Palette = Palette {
    is_dark: false,
    surface: Color32::from_rgb(244, 246, 250),
    surface_gradient_end: Color32::from_rgb(234, 238, 245),
    surface_container_low: Color32::from_rgb(234, 238, 245),
    surface_container: Color32::from_rgb(255, 255, 255),
    surface_container_high: Color32::from_rgb(225, 230, 240),
    surface_container_highest: Color32::from_rgb(210, 217, 230),
    primary: Color32::from_rgb(37, 99, 235),
    on_primary: Color32::WHITE,
    primary_container: Color32::from_rgb(220, 231, 255),
    on_primary_container: Color32::from_rgb(17, 50, 117),
    secondary_container: Color32::from_rgb(226, 231, 241),
    on_secondary_container: Color32::from_rgb(28, 34, 48),
    outline: Color32::from_rgb(94, 103, 125),
    outline_variant: Color32::from_rgb(197, 205, 220),
    on_surface: Color32::from_rgb(20, 25, 35),
    on_surface_variant: Color32::from_rgb(77, 85, 104),
    success: Color32::from_rgb(5, 150, 105),
    danger: Color32::from_rgb(220, 38, 38),
    error_container: Color32::from_rgb(254, 226, 226),
    overlay_scrim: Color32::from_rgba_premultiplied(235, 237, 241, 246),
    card_shadow: Color32::from_rgba_premultiplied(1, 2, 3, 22),
    showcase_bg: Color32::from_rgb(230, 234, 242),
};

pub fn dpi_stage_color(idx: usize, is_dark: bool) -> Color32 {
    if is_dark {
        match idx {
            0 => Color32::from_rgb(248, 113, 113), // Coral Red
            1 => Color32::from_rgb(52, 211, 153),  // Emerald
            2 => Color32::from_rgb(96, 165, 250),  // Sky Blue
            3 => Color32::from_rgb(34, 211, 238),  // Cyan
            4 => Color32::from_rgb(251, 191, 36),  // Amber
            _ => Color32::from_rgb(167, 139, 250), // Violet
        }
    } else {
        match idx {
            0 => Color32::from_rgb(220, 38, 38),   // Ruby Red
            1 => Color32::from_rgb(5, 150, 105),   // Deep Emerald
            2 => Color32::from_rgb(37, 99, 235),   // Cobalt Blue
            3 => Color32::from_rgb(8, 145, 178),   // Deep Teal
            4 => Color32::from_rgb(180, 105, 8),   // Rich Amber
            _ => Color32::from_rgb(109, 40, 217),  // Deep Purple
        }
    }
}

pub fn render_brand_mark(ui: &mut egui::Ui, compact: bool) {
    let p = palette();
    let h = if compact { 19.0 } else { 22.0 };
    let w = h * (LOGO_HQ_NATURAL_SIZE.0 / LOGO_HQ_NATURAL_SIZE.1);
    let (uri, bytes) = if p.is_dark {
        ("bytes://logo_dark.png", LOGO_DARK_PNG)
    } else {
        ("bytes://logo_light.png", LOGO_LIGHT_PNG)
    };
    ui.add(egui::Image::from_bytes(uri, bytes).fit_to_exact_size(Vec2::new(w, h)));
}

#[inline]
pub fn palette() -> Palette {
    if IS_DARK.load(Ordering::Relaxed) {
        DARK_PALETTE
    } else {
        LIGHT_PALETTE
    }
}

pub fn color_lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

pub fn fit_inside(bounds: Rect, natural_w: f32, natural_h: f32) -> Rect {
    if natural_w <= 0.0 || natural_h <= 0.0 || bounds.width() <= 0.0 || bounds.height() <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / natural_w).min(bounds.height() / natural_h);
    Rect::from_center_size(bounds.center(), Vec2::new(natural_w * scale, natural_h * scale))
}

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

pub fn install_fonts(ctx: &egui::Context) {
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
    fonts.families.insert(
        FontFamily::Name("medium".into()),
        vec!["roboto_medium".to_owned(), "roboto_regular".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("bold".into()),
        vec!["roboto_bold".to_owned(), "roboto_medium".to_owned()],
    );

    ctx.set_fonts(fonts);
}

pub fn sync_theme(ctx: &egui::Context, mode: ThemeMode) {
    let effective_dark = match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => !matches!(ctx.system_theme(), Some(egui::Theme::Light)),
    };
    let prev = IS_DARK.swap(effective_dark, Ordering::Relaxed);
    let first = !STYLE_INITIALIZED.swap(true, Ordering::Relaxed);
    if !first && prev == effective_dark {
        return;
    }

    let p = if effective_dark {
        DARK_PALETTE
    } else {
        LIGHT_PALETTE
    };

    let mut style = (*ctx.style()).clone();
    style.interaction.selectable_labels = false;
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(16.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(24.0);
    style.animation_time = 0.14;

    let mut visuals = if effective_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.surface;
    visuals.window_fill = p.surface_container;
    visuals.extreme_bg_color = p.surface_container_low;
    visuals.faint_bg_color = p.surface_container;
    visuals.window_rounding = Rounding::same(20.0);
    visuals.window_stroke = Stroke::new(1.0_f32, p.outline_variant);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 8.0),
        blur: 24.0,
        spread: 0.0,
        color: p.card_shadow,
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 14.0,
        spread: 0.0,
        color: p.card_shadow,
    };
    visuals.widgets.noninteractive.bg_fill = p.surface_container;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.on_surface);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.outline_variant);
    visuals.widgets.inactive.bg_fill = p.surface_container_high;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.on_surface);
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.rounding = Rounding::same(12.0);
    visuals.widgets.hovered.bg_fill = p.surface_container_highest;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.on_surface);
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.rounding = Rounding::same(12.0);
    visuals.widgets.active.bg_fill = p.primary;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.on_primary);
    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.on_primary);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn m3_card_frame() -> egui::Frame {
    let p = palette();
    egui::Frame::none()
        .fill(p.surface_container)
        .stroke(Stroke::new(1.0_f32, p.outline_variant))
        .rounding(Rounding::same(20.0))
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
    let p = palette();
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, p.on_primary))
            .fill(p.primary)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_tonal_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    let p = palette();
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, p.on_primary_container))
            .fill(p.primary_container)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_secondary_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    let p = palette();
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, p.on_secondary_container))
            .fill(p.secondary_container)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_outlined_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    let p = palette();
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, p.on_surface))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, p.outline_variant))
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

pub fn m3_danger_button(label: &str, min_size: Vec2) -> ClickButton<'_> {
    let p = palette();
    let (fill, fg) = if p.is_dark {
        (Color32::from_rgb(204, 52, 60), Color32::WHITE)
    } else {
        (p.danger, Color32::WHITE)
    };
    ClickButton(
        egui::Button::new(medium_text(label, 13.5, fg))
            .fill(fill)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(min_size.y * 0.5))
            .min_size(min_size),
    )
}

/// Animated M3 Expressive Segmented Pill Button
pub fn m3_segmented_pill(ui: &mut egui::Ui, selected: bool, label: &str, min_w: f32) -> bool {
    let p = palette();
    let height = 36.0;
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_medium(13.0), p.on_surface);
    let w = (galley.size().x + 28.0).max(min_w);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    hand_on_hover(&resp);

    let sel_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("sel"), selected, 0.14);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.10);

    let base_fill = color_lerp(p.surface_container_high, p.surface_container_highest, hov_t * 0.6);
    let fill = color_lerp(base_fill, p.primary_container, sel_t);
    let text_col = color_lerp(p.on_surface_variant, p.on_primary_container, sel_t);
    let rounding = Rounding::same(10.0 + 8.0 * sel_t);
    let stroke = if sel_t > 0.01 {
        Stroke::new(1.0_f32, color_lerp(Color32::TRANSPARENT, p.primary, sel_t))
    } else {
        Stroke::NONE
    };

    ui.painter().rect(rect, rounding, fill, stroke);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(13.0),
        text_col,
    );

    resp.clicked()
}

/// Compact animated System / Light / Dark segmented theme selector.
pub fn m3_theme_selector(ui: &mut egui::Ui, mode: &mut ThemeMode, compact: bool) -> bool {
    let p = palette();
    let h = if compact { 32.0 } else { 36.0 };
    let seg_w = if compact { 58.0 } else { 78.0 };
    let pad = 3.0;
    let total_w = seg_w * 3.0 + pad * 2.0;
    let font_sz = if compact { 12.0 } else { 13.0 };

    let (track_r, _) = ui.allocate_exact_size(Vec2::new(total_w, h), Sense::hover());
    ui.painter().rect(
        track_r,
        Rounding::same(h * 0.5),
        p.surface_container_low,
        Stroke::new(1.0_f32, p.outline_variant),
    );

    let target_idx = match *mode {
        ThemeMode::System => 0.0,
        ThemeMode::Light => 1.0,
        ThemeMode::Dark => 2.0,
    };
    let anim_id = ui.make_persistent_id(if compact {
        "theme_seg_compact"
    } else {
        "theme_seg_full"
    });
    let anim_idx = ui.ctx().animate_value_with_time(anim_id, target_idx, 0.16);
    let pill_h = h - pad * 2.0;
    let pill_r = Rect::from_min_size(
        Pos2::new(track_r.left() + pad + anim_idx * seg_w, track_r.top() + pad),
        Vec2::new(seg_w, pill_h),
    );
    ui.painter()
        .rect_filled(pill_r, Rounding::same(pill_h * 0.5), p.primary_container);

    let mut changed = false;
    for (i, (val, label)) in [
        (ThemeMode::System, "System"),
        (ThemeMode::Light, "Light"),
        (ThemeMode::Dark, "Dark"),
    ]
    .into_iter()
    .enumerate()
    {
        let seg_r = Rect::from_min_size(
            Pos2::new(track_r.left() + pad + (i as f32) * seg_w, track_r.top() + pad),
            Vec2::new(seg_w, pill_h),
        );
        let resp = ui.interact(seg_r, anim_id.with(i), Sense::click());
        hand_on_hover(&resp);
        let active_t = (1.0 - (anim_idx - i as f32).abs()).clamp(0.0, 1.0);
        let col = color_lerp(p.on_surface_variant, p.on_primary_container, active_t);
        ui.painter().text(
            seg_r.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font_medium(font_sz),
            col,
        );
        if resp.clicked() && *mode != val {
            *mode = val;
            changed = true;
        }
    }

    changed
}

/// Animated Material 3 Switch (52x30 track, sliding morphing thumb)
pub fn m3_switch(ui: &mut egui::Ui, checked: &mut bool) -> bool {
    let p = palette();
    let enabled = ui.is_enabled();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(52.0, 30.0), Sense::click());
    if enabled {
        hand_on_hover(&resp);
        if resp.clicked() {
            *checked = !*checked;
        }
    }

    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("sw"), *checked, 0.14);
    let track_fill = color_lerp(p.surface_container_highest, p.primary, t);
    let track_stroke = if t < 0.99 {
        Stroke::new(1.5_f32, color_lerp(p.outline, Color32::TRANSPARENT, t))
    } else {
        Stroke::NONE
    };
    let thumb_fill = color_lerp(p.outline, p.on_primary, t);
    let thumb_r = 8.0 + 3.0 * t;
    let thumb_x = rect.left() + 15.0 + (rect.width() - 30.0) * t;

    let alpha_mul = if enabled { 1.0 } else { 0.45 };
    let apply_alpha = |c: Color32| {
        if enabled {
            c
        } else {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * alpha_mul) as u8)
        }
    };

    ui.painter().rect(
        rect,
        Rounding::same(15.0),
        apply_alpha(track_fill),
        Stroke::new(track_stroke.width, apply_alpha(track_stroke.color)),
    );
    ui.painter().circle_filled(
        Pos2::new(thumb_x, rect.center().y),
        thumb_r,
        apply_alpha(thumb_fill),
    );

    enabled && resp.clicked()
}

/// Animated Material 3 Expressive Chunky Slider (14px rounded track + morphing pill handle)
pub fn m3_chunky_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    accent: Color32,
) -> (bool, bool) {
    let p = palette();
    let (area, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click_and_drag());
    let track_h = 14.0;
    let track_rect = Rect::from_center_size(area.center(), Vec2::new(width, track_h));
    let span = (max - min).max(1.0);
    let usable_w = (width - 8.0).max(1.0);
    let frac = ((*value - min) / span).clamp(0.0, 1.0);
    let handle_x = track_rect.left() + 4.0 + frac * usable_w;

    let active_t = ui.ctx().animate_bool_with_time(
        resp.id.with("sl_act"),
        resp.hovered() || resp.dragged(),
        0.10,
    );
    let handle_w = 5.0 + 2.5 * active_t;
    let handle_h = 26.0 + 4.0 * active_t;

    let active_right = (handle_x - (handle_w * 0.5 + 3.0)).max(track_rect.left());
    if active_right > track_rect.left() + 2.0 {
        let active_rect = Rect::from_min_max(
            track_rect.min,
            Pos2::new(active_right, track_rect.bottom()),
        );
        ui.painter()
            .rect_filled(active_rect, Rounding::same(7.0), accent);
    }

    let inactive_left = (handle_x + (handle_w * 0.5 + 3.0)).min(track_rect.right());
    if track_rect.right() > inactive_left + 2.0 {
        let inactive_rect = Rect::from_min_max(
            Pos2::new(inactive_left, track_rect.top()),
            track_rect.max,
        );
        ui.painter()
            .rect_filled(inactive_rect, Rounding::same(7.0), p.surface_container_highest);
        ui.painter().circle_filled(
            Pos2::new(track_rect.right() - 6.0, track_rect.center().y),
            2.2,
            accent,
        );
    }

    let handle_rect = Rect::from_center_size(
        Pos2::new(handle_x, track_rect.center().y),
        Vec2::new(handle_w, handle_h),
    );
    ui.painter()
        .rect_filled(handle_rect, Rounding::same(handle_w * 0.5), accent);

    if resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if resp.hovered() {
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

pub fn centered_modal_buttons(ui: &mut egui::Ui, row_w: f32, add_buttons: impl FnOnce(&mut egui::Ui)) {
    let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(side_pad);
        add_buttons(ui);
    });
}

pub fn child_ui(ui: &mut egui::Ui, rect: egui::Rect, body: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        body,
    );
}
