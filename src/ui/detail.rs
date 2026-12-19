use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::assets::{SVG_ARROW_LEFT, SVG_MODE_DONGLE, SVG_MODE_USB};
use crate::models::{
    ConnectMode, ExportedProfileFile, Macro, MouseModelSpec, MouseProfile, MAX_PROFILES,
};
use crate::strings::tr;
use crate::ui::dpi_tab::{render_dpi_tab, DpiTabState};
use crate::ui::keys_tab::{render_keys_tab, KeysTabAction, KeysTabState};
use crate::ui::others_tab::{render_others_tab, OthersAction, OthersTabState};
use crate::ui::performance_tab::{render_performance_tab, PerfAction, PerformanceTabState};
use crate::ui::theme::{
    body_text, centered_modal_buttons, child_ui, color_lerp, display_text, font_medium,
    hand_on_hover, m3_danger_button, m3_filled_button, m3_outlined_button, m3_secondary_button,
    m3_tonal_button, medium_text, palette, render_brand_mark, ClickButton,
};
use crate::ui::toast::{ToastKind, ToastManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailTab {
    KeyRemapping,
    Dpi,
    Performance,
    Others,
}

pub struct DetailState {
    pub active_tab: DetailTab,
    pub keys_state: KeysTabState,
    pub dpi_state: DpiTabState,
    pub perf_state: PerformanceTabState,
    pub others_state: OthersTabState,
    pub show_create_modal: bool,
    pub create_name: String,
    pub create_error: String,
    pub rename_idx: Option<usize>,
    pub rename_name: String,
    pub rename_error: String,
    pub delete_idx: Option<usize>,
    pub open_menu_idx: Option<usize>,
}

impl Default for DetailState {
    fn default() -> Self {
        Self {
            active_tab: DetailTab::KeyRemapping,
            keys_state: KeysTabState::default(),
            dpi_state: DpiTabState::default(),
            perf_state: PerformanceTabState::default(),
            others_state: OthersTabState::default(),
            show_create_modal: false,
            create_name: String::new(),
            create_error: String::new(),
            rename_idx: None,
            rename_name: String::new(),
            rename_error: String::new(),
            delete_idx: None,
            open_menu_idx: None,
        }
    }
}

pub enum DetailEvent {
    None,
    NavigateBack,
    ProfilesChanged,
    SwitchProfile(usize),
    KeysUpdated,
    ResetSingleKey(usize),
    ResetAllKeys,
    ConfigUpdated,
    LightModeUpdated(u8),
    MacrosUpdated,
    MacroDeleted(usize),
    RestoreFactorySettings,
}

#[allow(clippy::too_many_arguments)]
pub fn render_detail_screen(
    ui: &mut egui::Ui,
    state: &mut DetailState,
    model: &MouseModelSpec,
    connect_mode: ConnectMode,
    firmware_version: &str,
    battery: u8,
    charge_flag: u8,
    has_macro_type4: bool,
    profiles: &mut Vec<MouseProfile>,
    profile_index: usize,
    macros: &mut Vec<Macro>,
    toasts: &mut ToastManager,
) -> DetailEvent {
    let p = palette();
    let mut event = DetailEvent::None;
    let full_rect = ui.max_rect();

    ui.painter().rect_filled(full_rect, Rounding::ZERO, p.surface);

    // Top App Bar (64px)
    let header_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 64.0));
    ui.painter()
        .rect_filled(header_rect, Rounding::ZERO, p.surface_container_low);
    ui.painter().line_segment(
        [
            Pos2::new(header_rect.left(), header_rect.bottom()),
            Pos2::new(header_rect.right(), header_rect.bottom()),
        ],
        Stroke::new(1.0_f32, p.outline_variant),
    );

    child_ui(ui, header_rect.shrink2(Vec2::new(20.0, 0.0)), |ui| {
        ui.horizontal_centered(|ui| {
            let back_btn_r = ui.allocate_exact_size(Vec2::new(112.0, 36.0), Sense::click());
            hand_on_hover(&back_btn_r.1);
            let hov_t = ui
                .ctx()
                .animate_bool_with_time(back_btn_r.1.id.with("back_hov"), back_btn_r.1.hovered(), 0.12);
            ui.painter().rect(
                back_btn_r.0,
                Rounding::same(18.0),
                color_lerp(p.surface_container, p.surface_container_high, hov_t),
                Stroke::new(1.0_f32, p.outline_variant),
            );
            child_ui(ui, back_btn_r.0.shrink2(Vec2::new(14.0, 0.0)), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(
                        egui::Image::from_bytes("bytes://arrow-left.svg", SVG_ARROW_LEFT)
                            .fit_to_exact_size(Vec2::new(15.0, 15.0))
                            .tint(p.on_surface),
                    );
                    ui.label(medium_text("Devices", 13.0, p.on_surface));
                });
            });
            if back_btn_r.1.clicked() {
                event = DetailEvent::NavigateBack;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                render_brand_mark(ui, true);

                if battery > 0 {
                    ui.add_space(12.0);
                    render_battery_pill(ui, battery, charge_flag);
                }
            });
        });
    });

    let body_top = header_rect.bottom();
    let body_h = (full_rect.bottom() - body_top).max(100.0);

    // Left Navigation Drawer (256px)
    let sidebar_rect = Rect::from_min_size(
        Pos2::new(full_rect.left(), body_top),
        Vec2::new(256.0, body_h),
    );
    ui.painter()
        .rect_filled(sidebar_rect, Rounding::ZERO, p.surface_container_low);
    ui.painter().line_segment(
        [
            Pos2::new(sidebar_rect.right(), sidebar_rect.top()),
            Pos2::new(sidebar_rect.right(), sidebar_rect.bottom()),
        ],
        Stroke::new(1.0_f32, p.outline_variant),
    );

    let sidebar_inner = sidebar_rect.shrink(16.0);

    child_ui(ui, sidebar_inner, |ui| {
        ui.vertical(|ui| {
            // Device status card
            egui::Frame::none()
                .fill(p.surface_container)
                .stroke(Stroke::new(1.0_f32, p.outline_variant))
                .rounding(Rounding::same(16.0))
                .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (dot_r, _) =
                            ui.allocate_exact_size(Vec2::new(10.0, 22.0), Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 4.5, p.success);
                        ui.vertical(|ui| {
                            ui.label(display_text(model.display_name, 16.5, p.on_surface));
                            ui.label(body_text(
                                tr(connect_mode.label_key()),
                                11.5,
                                p.on_surface_variant,
                            ));
                        });
                    });
                });

            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.label(medium_text("Profiles", 12.0, p.on_surface_variant));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(body_text(
                        &format!("{}/{}", profiles.len(), MAX_PROFILES),
                        11.5,
                        p.on_surface_variant,
                    ));
                });
            });
            ui.add_space(8.0);

            // Equal-width New + Import buttons (never overflows drawer)
            let at_limit = profiles.len() >= MAX_PROFILES;
            let btn_w = ((ui.available_width() - 8.0) * 0.5).max(80.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui
                    .add_enabled(
                        !at_limit,
                        m3_tonal_button("+ New", Vec2::new(btn_w, 36.0)),
                    )
                    .clicked()
                {
                    state.create_name.clear();
                    state.create_error.clear();
                    state.show_create_modal = true;
                }

                if ui
                    .add_enabled(
                        !at_limit,
                        m3_outlined_button(tr("import"), Vec2::new(btn_w, 36.0)),
                    )
                    .clicked()
                {
                    handle_import_profile(model, profiles, toasts, &mut event);
                }
            });
            ui.add_space(12.0);

            // Scrollable profile list
            egui::ScrollArea::vertical()
                .max_height((ui.available_height() - 8.0).max(80.0))
                .show(ui, |ui| {
                    for idx in 0..profiles.len() {
                        let is_active = profiles[idx].active;
                        let (row_rect, row_resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 44.0),
                            Sense::click(),
                        );

                        let sel_t = ui.ctx().animate_bool_with_time(
                            row_resp.id.with("prof_sel"),
                            is_active,
                            0.14,
                        );
                        let hov_t = ui.ctx().animate_bool_with_time(
                            row_resp.id.with("prof_hov"),
                            row_resp.hovered(),
                            0.10,
                        );

                        let base_bg = color_lerp(
                            Color32::TRANSPARENT,
                            p.surface_container_high,
                            hov_t * 0.7,
                        );
                        let bg = color_lerp(base_bg, p.primary_container, sel_t);
                        ui.painter().rect_filled(row_rect, Rounding::same(22.0), bg);

                        let name_text = tr(&profiles[idx].name);
                        let name_color = color_lerp(p.on_surface_variant, p.on_primary_container, sel_t);
                        let name_clip = Rect::from_min_max(
                            row_rect.min,
                            Pos2::new(row_rect.right() - 40.0, row_rect.bottom()),
                        );
                        ui.painter().with_clip_rect(name_clip).text(
                            Pos2::new(row_rect.left() + 16.0, row_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            name_text,
                            font_medium(13.0),
                            name_color,
                        );

                        // "..." action button
                        let menu_btn_rect = Rect::from_min_size(
                            Pos2::new(row_rect.right() - 34.0, row_rect.center().y - 13.0),
                            Vec2::new(26.0, 26.0),
                        );
                        let menu_resp = ui.allocate_rect(menu_btn_rect, Sense::click());
                        if menu_resp.hovered() {
                            ui.painter().circle_filled(
                                menu_btn_rect.center(),
                                12.0,
                                p.surface_container_highest,
                            );
                        }
                        let c = menu_btn_rect.center();
                        for dx in [-4.5_f32, 0.0, 4.5] {
                            ui.painter().circle_filled(
                                Pos2::new(c.x + dx, c.y),
                                1.45,
                                name_color,
                            );
                        }

                        if row_resp.hovered() || menu_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }

                        if menu_resp.clicked() {
                            state.open_menu_idx = if state.open_menu_idx == Some(idx) {
                                None
                            } else {
                                Some(idx)
                            };
                        } else if row_resp.clicked() && !is_active {
                            event = DetailEvent::SwitchProfile(idx);
                        }

                        if state.open_menu_idx == Some(idx) {
                            let screen = ui.ctx().screen_rect();
                            let pop_x = (menu_btn_rect.left() - 92.0)
                                .clamp(screen.left() + 8.0, screen.right() - 128.0);
                            let pop_y = (menu_btn_rect.bottom() + 4.0)
                                .min(screen.bottom() - 126.0);
                            let pop_pos = Pos2::new(pop_x, pop_y);
                            let area_resp = egui::Area::new(egui::Id::new(("profile_menu", idx)))
                                .fixed_pos(pop_pos)
                                .order(egui::Order::Foreground)
                                .show(ui.ctx(), |ui| {
                                    egui::Frame::none()
                                        .fill(p.surface_container)
                                        .stroke(Stroke::new(1.0_f32, p.outline_variant))
                                        .rounding(Rounding::same(14.0))
                                        .inner_margin(egui::Margin::same(6.0))
                                        .show(ui, |ui| {
                                            ui.set_width(118.0);
                                            if ui
                                                .add_enabled(
                                                    idx != 0,
                                                    ClickButton(
                                                        egui::Button::new(medium_text(
                                                            tr("rename"),
                                                            13.0,
                                                            p.on_surface,
                                                        ))
                                                        .min_size(Vec2::new(106.0, 32.0))
                                                        .rounding(Rounding::same(10.0))
                                                        .fill(Color32::TRANSPARENT),
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                state.rename_idx = Some(idx);
                                                state.rename_name = profiles[idx].name.clone();
                                                state.rename_error.clear();
                                                state.open_menu_idx = None;
                                            }
                                            if ui
                                                .add(ClickButton(
                                                    egui::Button::new(medium_text(
                                                        tr("export"),
                                                        13.0,
                                                        p.on_surface,
                                                    ))
                                                    .min_size(Vec2::new(106.0, 32.0))
                                                    .rounding(Rounding::same(10.0))
                                                    .fill(Color32::TRANSPARENT),
                                                ))
                                                .clicked()
                                            {
                                                state.open_menu_idx = None;
                                                handle_export_profile(model, &profiles[idx]);
                                            }
                                            if ui
                                                .add_enabled(
                                                    idx != 0,
                                                    ClickButton(
                                                        egui::Button::new(medium_text(
                                                            tr("delete"),
                                                            13.0,
                                                            p.danger,
                                                        ))
                                                        .min_size(Vec2::new(106.0, 32.0))
                                                        .rounding(Rounding::same(10.0))
                                                        .fill(Color32::TRANSPARENT),
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                state.open_menu_idx = None;
                                                if profiles[idx].active {
                                                    toasts.push(
                                                        tr("noAllowDel"),
                                                        None,
                                                        ToastKind::Error,
                                                    );
                                                } else {
                                                    state.delete_idx = Some(idx);
                                                }
                                            }
                                        });
                                });
                            let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                            let outside_click = ui.input(|i| i.pointer.any_click())
                                && !area_resp.response.hovered()
                                && !menu_resp.hovered();
                            if esc || outside_click {
                                state.open_menu_idx = None;
                            }
                        }
                        ui.add_space(4.0);
                    }
                });
        });
    });

    // Main content area
    let main_rect = Rect::from_min_size(
        Pos2::new(sidebar_rect.right(), body_top),
        Vec2::new((full_rect.right() - sidebar_rect.right()).max(200.0), body_h),
    );

    child_ui(ui, main_rect.shrink(24.0), |ui| {
        // Animated Sliding Connected Tab Bar + Connection Pill
        ui.horizontal(|ui| {
            let tabs = [
                (DetailTab::KeyRemapping, "Buttons"),
                (DetailTab::Dpi, "DPI"),
                (DetailTab::Performance, "Performance"),
                (DetailTab::Others, "Device"),
            ];
            let tab_w = 108.0;
            let tab_h = 38.0;
            let pad = 4.0;
            let track_w = tab_w * (tabs.len() as f32) + pad * 2.0;
            let (track_r, _) =
                ui.allocate_exact_size(Vec2::new(track_w, tab_h + pad * 2.0), Sense::hover());
            ui.painter().rect(
                track_r,
                Rounding::same((tab_h + pad * 2.0) * 0.5),
                p.surface_container_low,
                Stroke::new(1.0_f32, p.outline_variant),
            );

            let active_idx = tabs
                .iter()
                .position(|(t, _)| *t == state.active_tab)
                .unwrap_or(0) as f32;
            let anim_idx = ui
                .ctx()
                .animate_value_with_time(ui.make_persistent_id("detail_tab_slide"), active_idx, 0.17);
            let pill_r = Rect::from_min_size(
                Pos2::new(track_r.left() + pad + anim_idx * tab_w, track_r.top() + pad),
                Vec2::new(tab_w, tab_h),
            );
            ui.painter()
                .rect_filled(pill_r, Rounding::same(tab_h * 0.5), p.primary_container);

            for (i, (tab, label)) in tabs.into_iter().enumerate() {
                let seg_r = Rect::from_min_size(
                    Pos2::new(track_r.left() + pad + (i as f32) * tab_w, track_r.top() + pad),
                    Vec2::new(tab_w, tab_h),
                );
                let r = ui.interact(seg_r, ui.make_persistent_id(("detail_tab_btn", i)), Sense::click());
                hand_on_hover(&r);
                let t = (1.0 - (anim_idx - i as f32).abs()).clamp(0.0, 1.0);
                let col = color_lerp(p.on_surface_variant, p.on_primary_container, t);
                ui.painter().text(
                    seg_r.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    font_medium(13.5),
                    col,
                );
                if r.clicked() {
                    state.active_tab = tab;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::none()
                    .fill(p.primary_container)
                    .rounding(Rounding::same(18.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (svg_uri, svg_bytes) = if connect_mode.is_wired() {
                                ("bytes://mode_usb.svg", SVG_MODE_USB)
                            } else {
                                ("bytes://mode_dongle.svg", SVG_MODE_DONGLE)
                            };
                            ui.add(
                                egui::Image::from_bytes(svg_uri, svg_bytes)
                                    .fit_to_exact_size(Vec2::new(15.0, 15.0))
                                    .tint(p.on_primary_container),
                            );
                            ui.label(medium_text(
                                tr(connect_mode.label_key()),
                                12.5,
                                p.on_primary_container,
                            ));
                        });
                    });
            });
        });

        ui.add_space(20.0);

        if let Some(active_profile) = profiles.get_mut(profile_index) {
            match state.active_tab {
                DetailTab::KeyRemapping => {
                    match render_keys_tab(
                        ui,
                        &mut state.keys_state,
                        model,
                        &mut active_profile.mouse_keys,
                        macros,
                        has_macro_type4,
                        toasts,
                    ) {
                        KeysTabAction::KeysUpdated => event = DetailEvent::KeysUpdated,
                        KeysTabAction::ResetSingleKey(idx) => {
                            event = DetailEvent::ResetSingleKey(idx);
                        }
                        KeysTabAction::ResetAllKeys => event = DetailEvent::ResetAllKeys,
                        KeysTabAction::MacrosUpdated => event = DetailEvent::MacrosUpdated,
                        KeysTabAction::MacroDeleted(idx) => event = DetailEvent::MacroDeleted(idx),
                        KeysTabAction::None => {}
                    }
                }
                DetailTab::Dpi => {
                    if render_dpi_tab(
                        ui,
                        &mut state.dpi_state,
                        model,
                        &mut active_profile.default_config,
                    ) {
                        event = DetailEvent::ConfigUpdated;
                    }
                }
                DetailTab::Performance => {
                    match render_performance_tab(
                        ui,
                        &mut state.perf_state,
                        model,
                        connect_mode,
                        &mut active_profile.default_config,
                    ) {
                        PerfAction::ConfigChanged => event = DetailEvent::ConfigUpdated,
                        PerfAction::LightModeChanged(m) => {
                            event = DetailEvent::LightModeUpdated(m);
                        }
                        PerfAction::None => {}
                    }
                }
                DetailTab::Others => {
                    match render_others_tab(
                        ui,
                        &mut state.others_state,
                        model,
                        connect_mode,
                        firmware_version,
                        battery,
                        charge_flag,
                    ) {
                        OthersAction::RestoreFactory => {
                            event = DetailEvent::RestoreFactorySettings;
                        }
                        OthersAction::None => {}
                    }
                }
            }
        }
    });

    render_profile_modals(ui, state, profiles, profile_index, toasts, &mut event);

    event
}

fn render_battery_pill(ui: &mut egui::Ui, battery: u8, charge_flag: u8) {
    let p = palette();
    let pct = battery.min(100);
    let accent = if charge_flag != 0 || pct > 35 {
        p.success
    } else {
        p.danger
    };
    egui::Frame::none()
        .fill(p.surface_container)
        .stroke(Stroke::new(1.0_f32, p.outline_variant))
        .rounding(Rounding::same(16.0))
        .inner_margin(egui::Margin::symmetric(12.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_r, _) = ui.allocate_exact_size(Vec2::new(22.0, 12.0), Sense::hover());
                let body_r = Rect::from_min_size(icon_r.min, Vec2::new(19.0, 12.0));
                ui.painter().rect_stroke(
                    body_r,
                    Rounding::same(3.0),
                    Stroke::new(1.3_f32, p.on_surface_variant),
                );
                let nub_r = Rect::from_min_size(
                    Pos2::new(body_r.right(), body_r.center().y - 2.5),
                    Vec2::new(2.5, 5.0),
                );
                ui.painter()
                    .rect_filled(nub_r, Rounding::same(1.0), p.on_surface_variant);
                let fill_w = ((body_r.width() - 4.0) * (pct as f32 / 100.0)).max(2.0);
                let fill_r = Rect::from_min_size(
                    body_r.min + Vec2::new(2.0, 2.0),
                    Vec2::new(fill_w, body_r.height() - 4.0),
                );
                ui.painter()
                    .rect_filled(fill_r, Rounding::same(1.5), accent);

                let text = if charge_flag != 0 {
                    format!("{pct}% +")
                } else {
                    format!("{pct}%")
                };
                ui.label(medium_text(&text, 12.0, p.on_surface));
            });
        });
}

fn validate_profile_name(name: &str, profiles: &[MouseProfile], ignore_idx: Option<usize>) -> String {
    if name.trim().is_empty() {
        return tr("lengthNotAllowEmpty").to_string();
    }
    let len = name.chars().count();
    if !(1..=20).contains(&len) {
        return tr("lengthLimit").to_string();
    }
    if name
        .chars()
        .any(|c| matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || (c as u32) < 0x20)
    {
        return tr("invalidChars").to_string();
    }
    if profiles
        .iter()
        .enumerate()
        .any(|(i, p)| Some(i) != ignore_idx && p.name == name)
    {
        return tr("haveSameName").to_string();
    }
    String::new()
}

fn render_profile_modals(
    ui: &mut egui::Ui,
    state: &mut DetailState,
    profiles: &mut Vec<MouseProfile>,
    profile_index: usize,
    toasts: &mut ToastManager,
    event: &mut DetailEvent,
) {
    let p = palette();
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));

    if state.show_create_modal {
        if esc {
            state.show_create_modal = false;
        }
        egui::Window::new(tr("createConfigName"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(460.0, 224.0))
            .show(ui.ctx(), |ui| {
                ui.label(body_text(tr("createConfigTip"), 13.0, p.on_surface_variant));
                ui.add_space(12.0);
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.create_name)
                        .hint_text(tr("enterConfigName"))
                        .char_limit(20)
                        .margin(egui::Margin::symmetric(12.0, 10.0))
                        .desired_width(ui.available_width()),
                );
                if te.changed() {
                    state.create_error = validate_profile_name(&state.create_name, profiles, None);
                }
                ui.horizontal(|ui| {
                    if !state.create_error.is_empty() {
                        ui.label(body_text(&state.create_error, 12.0, p.danger));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(body_text(
                            &format!("{}/20", state.create_name.chars().count()),
                            12.0,
                            p.on_surface_variant,
                        ));
                    });
                });
                ui.add_space(18.0);
                let enter_submit = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let mut do_create = enter_submit;
                centered_modal_buttons(ui, 218.0, |ui| {
                    if ui
                        .add(m3_secondary_button(tr("cancel"), Vec2::new(104.0, 38.0)))
                        .clicked()
                    {
                        state.show_create_modal = false;
                        do_create = false;
                    }
                    if ui
                        .add(m3_filled_button(tr("ok"), Vec2::new(104.0, 38.0)))
                        .clicked()
                    {
                        do_create = true;
                    }
                });
                if do_create && state.show_create_modal {
                    let err = validate_profile_name(&state.create_name, profiles, None);
                    if err.is_empty() {
                        if let Some(base) = profiles.get(profile_index).cloned() {
                            profiles.push(MouseProfile {
                                name: state.create_name.clone(),
                                active: false,
                                mouse_keys: base.mouse_keys,
                                default_config: base.default_config,
                            });
                            state.show_create_modal = false;
                            toasts.push(tr("createSuccess"), None, ToastKind::Success);
                            *event = DetailEvent::ProfilesChanged;
                        }
                    } else {
                        state.create_error = err;
                    }
                }
            });
    }

    if let Some(idx) = state.rename_idx {
        if esc {
            state.rename_idx = None;
        }
        egui::Window::new(tr("rename"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(420.0, 198.0))
            .show(ui.ctx(), |ui| {
                ui.label(body_text(tr("enterConfigName"), 13.0, p.on_surface_variant));
                ui.add_space(10.0);
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.rename_name)
                        .char_limit(20)
                        .margin(egui::Margin::symmetric(12.0, 10.0))
                        .desired_width(ui.available_width()),
                );
                if te.changed() {
                    state.rename_error =
                        validate_profile_name(&state.rename_name, profiles, Some(idx));
                }
                if !state.rename_error.is_empty() {
                    ui.label(body_text(&state.rename_error, 12.0, p.danger));
                }
                ui.add_space(16.0);
                let ok = state.rename_error.is_empty() && !state.rename_name.trim().is_empty();
                let mut do_rename = ok && ui.input(|i| i.key_pressed(egui::Key::Enter));
                centered_modal_buttons(ui, 210.0, |ui| {
                    if ui
                        .add(m3_secondary_button(tr("cancel"), Vec2::new(100.0, 36.0)))
                        .clicked()
                    {
                        state.rename_idx = None;
                        do_rename = false;
                    }
                    if ui
                        .add_enabled(ok, m3_filled_button(tr("ok"), Vec2::new(100.0, 36.0)))
                        .clicked()
                    {
                        do_rename = true;
                    }
                });
                if do_rename && state.rename_idx.is_some() {
                    if let Some(prof) = profiles.get_mut(idx) {
                        prof.name = state.rename_name.clone();
                    }
                    state.rename_idx = None;
                    toasts.push(tr("succeededRename"), None, ToastKind::Success);
                    *event = DetailEvent::ProfilesChanged;
                }
            });
    }

    if let Some(idx) = state.delete_idx {
        if esc {
            state.delete_idx = None;
        }
        let name = profiles.get(idx).map(|p| p.name.clone()).unwrap_or_default();
        egui::Window::new(tr("delConfigFile"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(420.0, 160.0))
            .show(ui.ctx(), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(body_text(
                        &format!("{}{}{}", tr("sureDelPre"), name, tr("sureDelAfter")),
                        13.5,
                        p.on_surface,
                    ));
                    ui.add_space(20.0);
                    centered_modal_buttons(ui, 210.0, |ui| {
                        if ui
                            .add(m3_secondary_button(tr("cancel"), Vec2::new(100.0, 36.0)))
                            .clicked()
                        {
                            state.delete_idx = None;
                        }
                        if ui
                            .add(m3_danger_button(tr("delete"), Vec2::new(100.0, 36.0)))
                            .clicked()
                        {
                            if idx < profiles.len() {
                                profiles.remove(idx);
                            }
                            state.delete_idx = None;
                            toasts.push(tr("deleteSuccess"), None, ToastKind::Success);
                            *event = DetailEvent::ProfilesChanged;
                        }
                    });
                });
            });
    }
}

fn handle_import_profile(
    model: &MouseModelSpec,
    profiles: &mut Vec<MouseProfile>,
    toasts: &mut ToastManager,
    event: &mut DetailEvent,
) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        toasts.push(
            tr("importFail"),
            Some(tr("failTypeError").into()),
            ToastKind::Error,
        );
        return;
    };
    let Ok(parsed) = serde_json::from_str::<ExportedProfileFile>(&text) else {
        toasts.push(
            tr("importFail"),
            Some(tr("failTypeError").into()),
            ToastKind::Error,
        );
        return;
    };
    if parsed.device_model != model.display_name {
        toasts.push(tr("notApplicable"), None, ToastKind::Error);
        return;
    }
    if profiles.len() >= MAX_PROFILES {
        toasts.push(
            tr("importFail"),
            Some(tr("maxLimit").into()),
            ToastKind::Error,
        );
        return;
    }
    let mut name = parsed.profile_data.name.clone();
    let mut n = 1;
    while profiles.iter().any(|p| p.name == name) {
        name = format!("{}({})", parsed.profile_data.name, n);
        n += 1;
    }
    let mut imported = parsed.profile_data;
    imported.name = name;
    imported.active = false;
    profiles.push(imported);
    toasts.push(tr("importSuccess"), None, ToastKind::Success);
    *event = DetailEvent::ProfilesChanged;
}

fn handle_export_profile(model: &MouseModelSpec, profile: &MouseProfile) {
    let file_name = format!("{}.json", tr(&profile.name));
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name(&file_name)
        .add_filter("JSON", &["json"])
        .save_file()
    {
        let payload = ExportedProfileFile {
            device_model: model.display_name.to_string(),
            profile_data: profile.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = std::fs::write(path, json);
        }
    }
}
