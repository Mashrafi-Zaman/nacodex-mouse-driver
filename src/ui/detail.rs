use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::assets::{LOGO_PNG, SVG_ARROW_LEFT, SVG_MODE_DONGLE, SVG_MODE_USB};
use crate::models::{
    ConnectMode, ExportedProfileFile, Macro, MouseModelSpec, MouseProfile, MAX_PROFILES,
};
use crate::strings::tr;
use crate::ui::dpi_tab::{render_dpi_tab, DpiTabState};
use crate::ui::keys_tab::{render_keys_tab, KeysTabAction, KeysTabState};
use crate::ui::others_tab::{render_others_tab, OthersTabState};
use crate::ui::performance_tab::{render_performance_tab, PerfAction, PerformanceTabState};
use crate::ui::theme::{
    body_text, child_ui, display_text, font_medium, m3_danger_button, m3_filled_button,
    m3_outlined_button, m3_secondary_button, m3_tonal_button, medium_text, ClickButton, DANGER,
    ON_PRIMARY_CONTAINER, ON_SURFACE, ON_SURFACE_VARIANT, OUTLINE_VARIANT, PRIMARY_CONTAINER,
    SUCCESS, SURFACE, SURFACE_CONTAINER, SURFACE_CONTAINER_HIGH, SURFACE_CONTAINER_LOW,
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
    RestoreFactorySettings,
}

#[allow(clippy::too_many_arguments)]
pub fn render_detail_screen(
    ui: &mut egui::Ui,
    state: &mut DetailState,
    model: &MouseModelSpec,
    connect_mode: ConnectMode,
    firmware_version: &str,
    has_macro_type4: bool,
    profiles: &mut Vec<MouseProfile>,
    profile_index: usize,
    macros: &mut Vec<Macro>,
    toasts: &mut ToastManager,
) -> DetailEvent {
    let mut event = DetailEvent::None;
    let full_rect = ui.max_rect();

    ui.painter().rect_filled(full_rect, Rounding::ZERO, SURFACE);

    // M3 Top App Bar (64px)
    let header_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 64.0));
    ui.painter()
        .rect_filled(header_rect, Rounding::ZERO, SURFACE_CONTAINER_LOW);

    child_ui(ui, header_rect.shrink2(Vec2::new(20.0, 0.0)), |ui| {
        ui.horizontal_centered(|ui| {
            let back_btn_r = ui.allocate_exact_size(Vec2::new(118.0, 38.0), Sense::click());
            let hovered = back_btn_r.1.hovered();
            ui.painter().rect_filled(
                back_btn_r.0,
                Rounding::same(19.0),
                if hovered {
                    SURFACE_CONTAINER_HIGH
                } else {
                    SURFACE_CONTAINER
                },
            );
            child_ui(ui, back_btn_r.0.shrink2(Vec2::new(14.0, 0.0)), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(
                        egui::Image::from_bytes("bytes://arrow-left.svg", SVG_ARROW_LEFT)
                            .fit_to_exact_size(Vec2::new(16.0, 16.0)),
                    );
                    ui.label(medium_text("Devices", 13.5, ON_SURFACE));
                });
            });
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if back_btn_r.1.clicked() {
                event = DetailEvent::NavigateBack;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://logo.png", LOGO_PNG)
                        .max_height(28.0)
                        .maintain_aspect_ratio(true),
                );
            });
        });
    });

    let body_top = header_rect.bottom();
    let body_h = (full_rect.bottom() - body_top).max(100.0);

    // M3 Expressive Navigation Drawer (252px)
    let sidebar_rect = Rect::from_min_size(
        Pos2::new(full_rect.left(), body_top),
        Vec2::new(252.0, body_h),
    );
    ui.painter()
        .rect_filled(sidebar_rect, Rounding::ZERO, SURFACE_CONTAINER_LOW);

    child_ui(ui, sidebar_rect.shrink(16.0), |ui| {
        ui.vertical(|ui| {
            // Device status chip
            egui::Frame::none()
                .fill(SURFACE_CONTAINER)
                .rounding(Rounding::same(18.0))
                .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (dot_r, _) =
                            ui.allocate_exact_size(Vec2::new(10.0, 24.0), Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 4.5, SUCCESS);
                        ui.label(display_text(model.display_name, 18.0, ON_SURFACE));
                    });
                });

            ui.add_space(16.0);
            ui.label(medium_text("Profiles", 12.0, ON_SURFACE_VARIANT));
            ui.add_space(8.0);

            // M3 Extended FAB + Tonal Import pill
            let at_limit = profiles.len() >= MAX_PROFILES;
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !at_limit,
                        m3_tonal_button("+ New", Vec2::new(106.0, 38.0)),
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
                        m3_outlined_button(tr("import"), Vec2::new(104.0, 38.0)),
                    )
                    .clicked()
                {
                    handle_import_profile(model, profiles, toasts, &mut event);
                }
            });
            ui.add_space(14.0);

            // M3 Pill Drawer Items
            egui::ScrollArea::vertical().show(ui, |ui| {
                for idx in 0..profiles.len() {
                    let is_active = profiles[idx].active;
                    let (row_rect, row_resp) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::click());

                    let bg = if is_active {
                        PRIMARY_CONTAINER
                    } else if row_resp.hovered() {
                        SURFACE_CONTAINER_HIGH
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter()
                        .rect_filled(row_rect, Rounding::same(24.0), bg);

                    let name_text = tr(&profiles[idx].name);
                    let name_color = if is_active {
                        ON_PRIMARY_CONTAINER
                    } else {
                        ON_SURFACE_VARIANT
                    };
                    ui.painter().text(
                        Pos2::new(row_rect.left() + 18.0, row_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        name_text,
                        font_medium(13.5),
                        name_color,
                    );

                    // "..." action button
                    let menu_btn_rect = Rect::from_min_size(
                        Pos2::new(row_rect.right() - 38.0, row_rect.center().y - 14.0),
                        Vec2::new(28.0, 28.0),
                    );
                    let menu_resp = ui.allocate_rect(menu_btn_rect, Sense::click());
                    ui.painter().text(
                        menu_btn_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "...",
                        font_medium(14.0),
                        name_color,
                    );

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
                        let pop_pos =
                            Pos2::new(menu_btn_rect.left() - 84.0, menu_btn_rect.bottom() + 4.0);
                        let area_resp = egui::Area::new(egui::Id::new(("profile_menu", idx)))
                            .fixed_pos(pop_pos)
                            .order(egui::Order::Foreground)
                            .show(ui.ctx(), |ui| {
                                egui::Frame::none()
                                    .fill(SURFACE_CONTAINER_HIGH)
                                    .stroke(Stroke::new(1.0_f32, OUTLINE_VARIANT))
                                    .rounding(Rounding::same(16.0))
                                    .inner_margin(egui::Margin::same(8.0))
                                    .show(ui, |ui| {
                                        ui.set_width(120.0);
                                        if ui
                                            .add_enabled(
                                                idx != 0,
                                                ClickButton(
                                                    egui::Button::new(medium_text(
                                                        tr("rename"),
                                                        13.0,
                                                        ON_SURFACE,
                                                    ))
                                                    .min_size(Vec2::new(104.0, 32.0))
                                                    .rounding(Rounding::same(12.0))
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
                                                    ON_SURFACE,
                                                ))
                                                .min_size(Vec2::new(104.0, 32.0))
                                                .rounding(Rounding::same(12.0))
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
                                                        DANGER,
                                                    ))
                                                    .min_size(Vec2::new(104.0, 32.0))
                                                    .rounding(Rounding::same(12.0))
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

    // Main content area to the right of drawer
    let main_rect = Rect::from_min_size(
        Pos2::new(sidebar_rect.right(), body_top),
        Vec2::new((full_rect.right() - sidebar_rect.right()).max(200.0), body_h),
    );

    child_ui(ui, main_rect.shrink(24.0), |ui| {
        // M3 Expressive Connected Tab Bar + Connection Pill
        ui.horizontal(|ui| {
            egui::Frame::none()
                .fill(SURFACE_CONTAINER_LOW)
                .rounding(Rounding::same(24.0))
                .inner_margin(egui::Margin::same(5.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (tab, label) in [
                            (DetailTab::KeyRemapping, "Buttons"),
                            (DetailTab::Dpi, "DPI"),
                            (DetailTab::Performance, "Performance"),
                            (DetailTab::Others, "Device"),
                        ] {
                            let active = state.active_tab == tab;
                            let fill = if active {
                                PRIMARY_CONTAINER
                            } else {
                                Color32::TRANSPARENT
                            };
                            let col = if active {
                                ON_PRIMARY_CONTAINER
                            } else {
                                ON_SURFACE_VARIANT
                            };
                            let btn = egui::Button::new(medium_text(label, 14.0, col))
                                .fill(fill)
                                .stroke(Stroke::NONE)
                                .rounding(Rounding::same(19.0))
                                .min_size(Vec2::new(108.0, 38.0));
                            let r = ui.add(btn);
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if r.clicked() {
                                state.active_tab = tab;
                            }
                        }
                    });
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::none()
                    .fill(PRIMARY_CONTAINER)
                    .rounding(Rounding::same(20.0))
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
                                    .fit_to_exact_size(Vec2::new(16.0, 16.0)),
                            );
                            ui.label(medium_text(
                                tr(connect_mode.label_key()),
                                13.0,
                                ON_PRIMARY_CONTAINER,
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
                    if render_others_tab(
                        ui,
                        &mut state.others_state,
                        model,
                        connect_mode,
                        firmware_version,
                    ) {
                        event = DetailEvent::RestoreFactorySettings;
                    }
                }
            }
        }
    });

    render_profile_modals(ui, state, profiles, profile_index, toasts, &mut event);

    event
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
    if state.show_create_modal {
        egui::Window::new(tr("createConfigName"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(460.0, 210.0))
            .show(ui.ctx(), |ui| {
                ui.label(body_text(tr("createConfigTip"), 13.5, ON_SURFACE_VARIANT));
                ui.add_space(12.0);
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.create_name)
                        .hint_text(tr("enterConfigName"))
                        .char_limit(20)
                        .desired_width(420.0),
                );
                if te.changed() {
                    state.create_error = validate_profile_name(&state.create_name, profiles, None);
                }
                ui.horizontal(|ui| {
                    if !state.create_error.is_empty() {
                        ui.label(body_text(&state.create_error, 12.0, DANGER));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(body_text(
                            &format!("{}/20", state.create_name.chars().count()),
                            12.0,
                            ON_SURFACE_VARIANT,
                        ));
                    });
                });
                ui.add_space(18.0);
                let row_w = 218.0;
                let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    if ui
                        .add(m3_secondary_button(tr("cancel"), Vec2::new(104.0, 38.0)))
                        .clicked()
                    {
                        state.show_create_modal = false;
                    }
                    ui.add_space(10.0);
                    if ui
                        .add(m3_filled_button(tr("ok"), Vec2::new(104.0, 38.0)))
                        .clicked()
                    {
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
            });
    }

    if let Some(idx) = state.rename_idx {
        egui::Window::new(tr("rename"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(400.0, 180.0))
            .show(ui.ctx(), |ui| {
                ui.label(body_text(tr("enterConfigName"), 13.5, ON_SURFACE_VARIANT));
                ui.add_space(8.0);
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.rename_name)
                        .char_limit(20)
                        .desired_width(360.0),
                );
                if te.changed() {
                    state.rename_error =
                        validate_profile_name(&state.rename_name, profiles, Some(idx));
                }
                if !state.rename_error.is_empty() {
                    ui.label(body_text(&state.rename_error, 12.0, DANGER));
                }
                ui.add_space(16.0);
                let row_w = 208.0;
                let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    if ui
                        .add(m3_secondary_button(tr("cancel"), Vec2::new(100.0, 36.0)))
                        .clicked()
                    {
                        state.rename_idx = None;
                    }
                    ui.add_space(8.0);
                    let ok = state.rename_error.is_empty() && !state.rename_name.trim().is_empty();
                    if ui
                        .add_enabled(ok, m3_filled_button(tr("ok"), Vec2::new(100.0, 36.0)))
                        .clicked()
                    {
                        if let Some(p) = profiles.get_mut(idx) {
                            p.name = state.rename_name.clone();
                        }
                        state.rename_idx = None;
                        toasts.push(tr("succeededRename"), None, ToastKind::Success);
                        *event = DetailEvent::ProfilesChanged;
                    }
                });
            });
    }

    if let Some(idx) = state.delete_idx {
        let name = profiles.get(idx).map(|p| p.name.clone()).unwrap_or_default();
        egui::Window::new(tr("delConfigFile"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(400.0, 160.0))
            .show(ui.ctx(), |ui| {
                ui.label(body_text(
                    &format!("{}{}{}", tr("sureDelPre"), name, tr("sureDelAfter")),
                    13.5,
                    ON_SURFACE,
                ));
                ui.add_space(18.0);
                let row_w = 208.0;
                let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    if ui
                        .add(m3_secondary_button(tr("cancel"), Vec2::new(100.0, 36.0)))
                        .clicked()
                    {
                        state.delete_idx = None;
                    }
                    ui.add_space(8.0);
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
        toasts.push(tr("importFail"), Some(tr("failTypeError").into()), ToastKind::Error);
        return;
    };
    let Ok(parsed) = serde_json::from_str::<ExportedProfileFile>(&text) else {
        toasts.push(tr("importFail"), Some(tr("failTypeError").into()), ToastKind::Error);
        return;
    };
    if parsed.device_model != model.display_name {
        toasts.push(tr("notApplicable"), None, ToastKind::Error);
        return;
    }
    if profiles.len() >= MAX_PROFILES {
        toasts.push(tr("importFail"), Some(tr("maxLimit").into()), ToastKind::Error);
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
