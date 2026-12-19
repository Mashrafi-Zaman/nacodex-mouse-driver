use std::time::Instant;

use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::assets::{mouse_image_bytes, mouse_image_natural_size, SVG_ICON_ERROR};
use crate::models::{
    egui_key_to_web_code, resolve_key_display_name, web_code_label,
    KeyCategory, Macro, MacroAction, MouseKey, MouseModelSpec, KEYBOARD_CATEGORIES, MAX_MACROS,
    ORDER_CATEGORIES, SYSTEM_CATEGORIES,
};
use crate::strings::tr;
use crate::ui::theme::{
    body_text, centered_modal_buttons, child_ui, color_lerp, display_text, fit_inside,
    font_medium, font_regular, hand_on_hover, m3_card_frame, m3_danger_button, m3_filled_button,
    m3_outlined_button, m3_secondary_button, m3_switch, medium_text, palette, ClickButton,
};
use crate::ui::toast::{ToastKind, ToastManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftPanelTab {
    System,
    Keyboard,
    Instruction,
    Macro,
}

#[derive(Debug, Clone)]
pub struct DragPayload {
    pub key_name: String,
    pub key_type: u8,
    pub code1: u8,
    pub code2: u8,
    pub code3: u8,
}

#[derive(Debug, Clone)]
pub enum MacroEditorMode {
    Closed,
    CreatingName {
        name: String,
    },
    CreatingType {
        name: String,
    },
    Editing {
        macro_idx: Option<usize>,
        draft: Macro,
        saved_once: bool,
        editing_name: bool,
        name_buf: String,
        use_standard_delay: bool,
        standard_delay: u32,
        standard_delay_buf: String,
        recording: bool,
        prev_mods: (bool, bool, bool),
        last_event_time: Option<Instant>,
        editing_action_idx: Option<usize>,
        delay_edit_buf: String,
        insert_menu_idx: Option<usize>,
        show_reset_confirm: bool,
        show_exit_confirm: bool,
    },
}

pub struct KeysTabState {
    pub sel_key_index: Option<usize>,
    pub left_tab: LeftPanelTab,
    pub search_query: String,
    pub sys_open: Vec<bool>,
    pub kb_open: Vec<bool>,
    pub order_open: Vec<bool>,
    pub selected_item_key: Option<String>,
    pub drag_payload: Option<DragPayload>,
    pub hovered_key_popup: Option<usize>,
    pub show_reset_all_modal: bool,
    pub macro_editor: MacroEditorMode,
    pub next_action_id: u64,
    pub stop_record_rect: Option<Rect>,
}

impl Default for KeysTabState {
    fn default() -> Self {
        Self {
            sel_key_index: None,
            left_tab: LeftPanelTab::System,
            search_query: String::new(),
            sys_open: vec![true; SYSTEM_CATEGORIES.len()],
            kb_open: vec![true; KEYBOARD_CATEGORIES.len()],
            order_open: vec![true; ORDER_CATEGORIES.len()],
            selected_item_key: None,
            drag_payload: None,
            hovered_key_popup: None,
            show_reset_all_modal: false,
            macro_editor: MacroEditorMode::Closed,
            next_action_id: 1,
            stop_record_rect: None,
        }
    }
}

pub enum KeysTabAction {
    None,
    KeysUpdated,
    ResetSingleKey(usize),
    ResetAllKeys,
    MacrosUpdated,
    MacroDeleted(usize),
}

pub fn render_keys_tab(
    ui: &mut egui::Ui,
    state: &mut KeysTabState,
    model: &MouseModelSpec,
    mouse_keys: &mut Vec<MouseKey>,
    macros: &mut Vec<Macro>,
    has_macro_type4: bool,
    toasts: &mut ToastManager,
) -> KeysTabAction {
    let p = palette();
    let mut action = KeysTabAction::None;

    if mouse_keys.is_empty() {
        return action;
    }

    let avail = ui.available_rect_before_wrap();

    let canvas_h = (avail.height() - 8.0).max(480.0);
    let panel_inner_h = (canvas_h - 32.0).max(368.0);

    let panel_gap = 16.0;
    let avail_w = avail.width();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if state.sel_key_index.is_some() {
            let left_outer_w = ((avail_w - panel_gap) * 0.5).max(340.0);
            let left_inner_w = (left_outer_w - 32.0).max(308.0);
            egui::Frame::none()
                .fill(p.surface_container)
                .stroke(Stroke::new(1.0_f32, p.outline_variant))
                .rounding(Rounding::same(20.0))
                .inner_margin(egui::Margin::same(16.0))
                .show(ui, |ui| {
                    ui.set_width(left_inner_w);
                    ui.set_height(panel_inner_h);
                    ui.vertical(|ui| {
                        ui.set_width(left_inner_w);
                        ui.set_height(panel_inner_h);
                        render_left_panel(ui, state, mouse_keys, macros, toasts, &mut action);
                    });
                });
            ui.add_space(panel_gap);
        }

        // Main mouse diagram canvas
        let rem_w = ui.available_width();
        let rem_h = canvas_h;
        let (area_rect, _) = ui.allocate_exact_size(Vec2::new(rem_w, rem_h), Sense::hover());

        ui.painter().rect(
            area_rect,
            Rounding::same(20.0),
            p.surface_container_low,
            Stroke::new(1.0_f32, p.outline_variant),
        );

        let hint = if let Some(idx) = state.sel_key_index {
            format!("Editing Button {} — click or drag an action", idx + 1)
        } else {
            "Select any button chip around the mouse to remap it".to_string()
        };
        ui.painter().text(
            Pos2::new(area_rect.center().x, area_rect.top() + 26.0),
            egui::Align2::CENTER_CENTER,
            hint,
            font_medium(12.5),
            p.on_surface_variant,
        );

        let scale = (rem_w / 600.0)
            .min((rem_h - 112.0) / 480.0)
            .clamp(0.68, 1.0);
        let mouse_box_w = 250.0 * scale;
        let mouse_box_h = 448.0 * scale;
        let mouse_origin = Pos2::new(
            area_rect.center().x - mouse_box_w * 0.5,
            area_rect.center().y - (mouse_box_h + 70.0 * scale) * 0.5 + 14.0,
        );

        let img_bounds = Rect::from_min_size(
            mouse_origin + Vec2::new(4.0 * scale, 6.0 * scale),
            Vec2::new(250.0 * scale, 442.0 * scale),
        );
        let (uri, bytes) = mouse_image_bytes(model.display_name);
        let (nat_w, nat_h) = mouse_image_natural_size(model.display_name);
        let img_rect = fit_inside(img_bounds, nat_w, nat_h);
        egui::Image::from_bytes(uri, bytes).paint_at(ui, img_rect);

        let count = model.keys_layout.len().min(mouse_keys.len());
        let all_default = (0..count).all(|i| mouse_keys[i].is_default_for(i));

        for idx in 0..count {
            let lay = &model.keys_layout[idx];
            let is_selected = state.sel_key_index == Some(idx);

            let dot_center = mouse_origin
                + Vec2::new(
                    (lay.key_dot_left + 6.0) * scale,
                    (lay.key_dot_top + 6.0) * scale,
                );

            let label_text = if mouse_keys[idx].key_type == 112 {
                mouse_keys[idx].key_name.clone()
            } else {
                tr(&mouse_keys[idx].key_name).to_string()
            };
            let font_id = font_medium((13.0 * scale).max(11.0));
            let galley =
                ui.painter()
                    .layout_no_wrap(label_text.clone(), font_id.clone(), p.on_surface);
            let box_w = (galley.size().x + 28.0 * scale).max(94.0 * scale);
            let box_h = (36.0 * scale).max(30.0);
            let box_x = if let Some(left) = lay.key_left {
                mouse_origin.x + left * scale
            } else if let Some(right) = lay.key_right {
                mouse_origin.x + mouse_box_w - right * scale - box_w
            } else {
                mouse_origin.x
            };
            let box_rect = Rect::from_min_size(
                Pos2::new(box_x, mouse_origin.y + lay.key_top * scale),
                Vec2::new(box_w, box_h),
            );

            let key_resp = ui.allocate_rect(box_rect, Sense::click());
            let sel_t = ui
                .ctx()
                .animate_bool_with_time(key_resp.id.with("k_sel"), is_selected, 0.14);
            let hov_t = ui
                .ctx()
                .animate_bool_with_time(key_resp.id.with("k_hov"), key_resp.hovered(), 0.10);

            let line_col = color_lerp(p.outline_variant, p.primary, sel_t.max(hov_t * 0.55));
            let l1_start = mouse_origin + Vec2::new(lay.line1_left * scale, lay.line1_top * scale);
            let l1_end = l1_start + Vec2::new(lay.line1_width * scale, 0.0);
            ui.painter()
                .line_segment([l1_start, l1_end], Stroke::new(1.5_f32, line_col));

            if lay.line2_width > 0.0 {
                let center = mouse_origin
                    + Vec2::new(
                        (lay.line2_left + lay.line2_width * 0.5) * scale,
                        lay.line2_top * scale,
                    );
                let rad = lay.line2_rotate_deg.to_radians();
                let half = (lay.line2_width * scale) * 0.5;
                let dx = half * rad.cos();
                let dy = half * rad.sin();
                ui.painter().line_segment(
                    [center - Vec2::new(dx, dy), center + Vec2::new(dx, dy)],
                    Stroke::new(1.5_f32, line_col),
                );
            }

            let dot_fill = color_lerp(p.on_surface_variant, p.primary, sel_t.max(hov_t * 0.7));
            ui.painter().circle(
                dot_center,
                (5.0 + 1.0 * sel_t) * scale,
                dot_fill,
                Stroke::new(2.0_f32, p.surface_container_low),
            );

            let base_bg = color_lerp(p.surface_container, p.surface_container_high, hov_t);
            let box_bg = color_lerp(base_bg, p.primary_container, sel_t);
            let text_col = color_lerp(p.on_surface, p.on_primary_container, sel_t);
            let border_col = color_lerp(p.outline_variant, p.primary, sel_t.max(hov_t * 0.4));

            ui.painter().rect(
                box_rect,
                Rounding::same(box_h * 0.5),
                box_bg,
                Stroke::new(1.0 + 0.5 * sel_t, border_col),
            );
            ui.painter().text(
                box_rect.center(),
                egui::Align2::CENTER_CENTER,
                label_text,
                font_id,
                text_col,
            );

            hand_on_hover(&key_resp);

            if key_resp.clicked() {
                if idx == 0 {
                    state.sel_key_index = None;
                    toasts.push(tr("leftBtnNoChange"), None, ToastKind::Info);
                } else if idx == 5 {
                    state.sel_key_index = None;
                    toasts.push(tr("DPIBtnNoChange"), None, ToastKind::Info);
                } else {
                    state.sel_key_index = Some(idx);
                }
            }

            if key_resp.hovered() && ui.input(|i| i.pointer.any_released()) {
                if let Some(payload) = state.drag_payload.take() {
                    assign_key_to_index(idx, payload, mouse_keys, toasts, &mut action);
                }
            }

            let is_def = mouse_keys[idx].is_default_for(idx);
            if !is_def && key_resp.hovered() {
                state.hovered_key_popup = Some(idx);
            }
            if !is_def && state.hovered_key_popup == Some(idx) {
                let screen = ui.ctx().screen_rect();
                let lbl = tr("restoreDefault");
                let lbl_w = ui
                    .painter()
                    .layout_no_wrap(lbl.to_string(), font_medium(13.5), p.on_primary)
                    .size()
                    .x;
                let btn_w = (lbl_w + 32.0).max(132.0);
                let pop_w = btn_w + 12.0;
                let px = (box_rect.center().x - pop_w * 0.5)
                    .clamp(screen.left() + 8.0, screen.right() - pop_w - 8.0);
                let py = (box_rect.bottom() + 6.0).min(screen.bottom() - 56.0);
                let area_resp = egui::Area::new(egui::Id::new(("restore_pop", idx)))
                    .fixed_pos(Pos2::new(px, py))
                    .order(egui::Order::Foreground)
                    .show(ui.ctx(), |ui| {
                        egui::Frame::none()
                            .fill(p.surface_container)
                            .stroke(Stroke::new(1.0_f32, p.outline_variant))
                            .rounding(Rounding::same(16.0))
                            .inner_margin(egui::Margin::same(6.0))
                            .show(ui, |ui| {
                                if ui
                                    .add(m3_filled_button(lbl, Vec2::new(btn_w, 32.0)))
                                    .clicked()
                                {
                                    state.hovered_key_popup = None;
                                    state.sel_key_index = None;
                                    action = KeysTabAction::ResetSingleKey(idx);
                                }
                            });
                    });
                if !key_resp.hovered() && !area_resp.response.hovered() {
                    state.hovered_key_popup = None;
                }
            }
        }

        // Bottom Reset All pill button centered directly beneath the mouse image
        let btn_w = 164.0;
        let btn_h = 38.0;
        let btn_y = (mouse_origin.y + mouse_box_h + 22.0).min(area_rect.bottom() - btn_h - 16.0);
        let btn_rect = Rect::from_center_size(
            Pos2::new(img_rect.center().x, btn_y + btn_h * 0.5),
            Vec2::new(btn_w, btn_h),
        );
        child_ui(ui, btn_rect, |ui| {
            ui.centered_and_justified(|ui| {
                if ui
                    .add_enabled(
                        !all_default,
                        m3_outlined_button("Reset All Keys", Vec2::new(btn_w, btn_h)),
                    )
                    .clicked()
                {
                    state.show_reset_all_modal = true;
                }
            });
        });
    });

    if ui.input(|i| i.pointer.any_released()) {
        state.drag_payload = None;
    }

    if let Some(ref payload) = state.drag_payload {
        if let Some(pos) = ui.ctx().pointer_latest_pos() {
            egui::Area::new(egui::Id::new("drag_preview"))
                .fixed_pos(pos + Vec2::new(12.0, 12.0))
                .order(egui::Order::Tooltip)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    egui::Frame::none()
                        .fill(p.primary)
                        .rounding(Rounding::same(16.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 8.0))
                        .show(ui, |ui| {
                            let label = if payload.key_type == 112 {
                                payload.key_name.clone()
                            } else {
                                tr(&payload.key_name).to_string()
                            };
                            ui.label(medium_text(&label, 13.0, p.on_primary));
                        });
                });
        }
    }

    if state.show_reset_all_modal {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            state.show_reset_all_modal = false;
        }
        egui::Window::new(tr("tips"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(410.0, 210.0))
            .show(ui.ctx(), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add(
                        egui::Image::from_bytes("bytes://icon_error.svg", SVG_ICON_ERROR)
                            .fit_to_exact_size(Vec2::new(38.0, 38.0)),
                    );
                    ui.add_space(12.0);
                    ui.label(body_text(tr("restAllDefaultComfirm"), 13.5, p.on_surface));
                    ui.add_space(22.0);
                    centered_modal_buttons(ui, 210.0, |ui| {
                        if ui
                            .add(m3_secondary_button(tr("cancel"), Vec2::new(100.0, 38.0)))
                            .clicked()
                        {
                            state.show_reset_all_modal = false;
                        }
                        if ui
                            .add(m3_danger_button(tr("reset"), Vec2::new(100.0, 38.0)))
                            .clicked()
                        {
                            state.show_reset_all_modal = false;
                            state.sel_key_index = None;
                            action = KeysTabAction::ResetAllKeys;
                        }
                    });
                });
            });
    }

    render_macro_overlay(
        ui,
        state,
        mouse_keys,
        macros,
        has_macro_type4,
        toasts,
        &mut action,
    );

    action
}

fn assign_key_to_index(
    idx: usize,
    payload: DragPayload,
    mouse_keys: &mut [MouseKey],
    toasts: &mut ToastManager,
    action: &mut KeysTabAction,
) {
    if idx == 0 {
        toasts.push(tr("leftBtnNoChange"), None, ToastKind::Info);
        return;
    }
    if let Some(mk) = mouse_keys.get_mut(idx) {
        mk.key_name = payload.key_name.clone();
        mk.key_type = payload.key_type;
        mk.code1 = payload.code1;
        mk.code2 = payload.code2;
        mk.code3 = payload.code3;
        let display = if payload.key_type == 112 {
            payload.key_name
        } else {
            tr(&payload.key_name).to_string()
        };
        toasts.push(format!("Assigned: {display}"), None, ToastKind::Info);
        *action = KeysTabAction::KeysUpdated;
    }
}

fn render_left_panel(
    ui: &mut egui::Ui,
    state: &mut KeysTabState,
    mouse_keys: &mut [MouseKey],
    macros: &mut Vec<Macro>,
    toasts: &mut ToastManager,
    action: &mut KeysTabAction,
) {
    let p = palette();

    ui.horizontal(|ui| {
        if let Some(idx) = state.sel_key_index {
            ui.label(display_text(
                &format!("Button {}", idx + 1),
                16.0,
                p.on_surface,
            ));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(m3_secondary_button("Done", Vec2::new(64.0, 28.0)))
                .clicked()
            {
                state.sel_key_index = None;
            }
        });
    });

    ui.add_space(10.0);

    // Animated 4-tab pill bar sized cleanly to panel width (no overflow)
    let tabs = [
        (LeftPanelTab::System, "System"),
        (LeftPanelTab::Keyboard, "Keys"),
        (LeftPanelTab::Instruction, "Shortcuts"),
        (LeftPanelTab::Macro, "Macro"),
    ];
    let pad = 3.0;
    let track_w = ui.available_width();
    let track_h = 36.0;
    let seg_w = (track_w - pad * 2.0) / (tabs.len() as f32);
    let (track_r, _) = ui.allocate_exact_size(Vec2::new(track_w, track_h), Sense::hover());
    ui.painter().rect(
        track_r,
        Rounding::same(track_h * 0.5),
        p.surface_container_low,
        Stroke::new(1.0_f32, p.outline_variant),
    );
    let active_idx = tabs
        .iter()
        .position(|(t, _)| *t == state.left_tab)
        .unwrap_or(0) as f32;
    let anim_idx = ui
        .ctx()
        .animate_value_with_time(ui.make_persistent_id("left_tab_slide"), active_idx, 0.14);
    let pill_h = track_h - pad * 2.0;
    let pill_r = Rect::from_min_size(
        Pos2::new(track_r.left() + pad + anim_idx * seg_w, track_r.top() + pad),
        Vec2::new(seg_w, pill_h),
    );
    ui.painter()
        .rect_filled(pill_r, Rounding::same(pill_h * 0.5), p.primary_container);

    for (i, (tab, label)) in tabs.into_iter().enumerate() {
        let seg_r = Rect::from_min_size(
            Pos2::new(track_r.left() + pad + (i as f32) * seg_w, track_r.top() + pad),
            Vec2::new(seg_w, pill_h),
        );
        let r = ui.interact(
            seg_r,
            ui.make_persistent_id(("left_tab_btn", i)),
            Sense::click(),
        );
        hand_on_hover(&r);
        let t = (1.0 - (anim_idx - i as f32).abs()).clamp(0.0, 1.0);
        ui.painter().text(
            seg_r.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font_medium(12.5),
            color_lerp(p.on_surface_variant, p.on_primary_container, t),
        );
        if r.clicked() {
            state.left_tab = tab;
        }
    }

    ui.add_space(12.0);

    if state.left_tab != LeftPanelTab::Macro {
        ui.add(
            egui::TextEdit::singleline(&mut state.search_query)
                .hint_text("Search actions...")
                .margin(egui::Margin::symmetric(12.0, 8.0))
                .desired_width(ui.available_width()),
        );
        ui.add_space(10.0);
    }

    let query = state.search_query.trim().to_lowercase();

    match state.left_tab {
        LeftPanelTab::System => {
            render_category_list(
                ui,
                SYSTEM_CATEGORIES,
                &mut state.sys_open,
                true,
                false,
                &query,
                state.sel_key_index,
                &mut state.selected_item_key,
                &mut state.drag_payload,
                mouse_keys,
                toasts,
                action,
            );
        }
        LeftPanelTab::Keyboard => {
            render_category_list(
                ui,
                KEYBOARD_CATEGORIES,
                &mut state.kb_open,
                false,
                false,
                &query,
                state.sel_key_index,
                &mut state.selected_item_key,
                &mut state.drag_payload,
                mouse_keys,
                toasts,
                action,
            );
        }
        LeftPanelTab::Instruction => {
            render_category_list(
                ui,
                ORDER_CATEGORIES,
                &mut state.order_open,
                true,
                true,
                &query,
                state.sel_key_index,
                &mut state.selected_item_key,
                &mut state.drag_payload,
                mouse_keys,
                toasts,
                action,
            );
        }
        LeftPanelTab::Macro => {
            let disabled = macros.len() >= MAX_MACROS;
            if ui
                .add_enabled(
                    !disabled,
                    m3_filled_button(
                        &format!("+  {}", tr("newMacro")),
                        Vec2::new(ui.available_width(), 38.0),
                    ),
                )
                .clicked()
            {
                state.macro_editor = MacroEditorMode::CreatingName {
                    name: String::new(),
                };
            }
            ui.add_space(12.0);

            egui::ScrollArea::vertical()
                .max_height((ui.available_height() - 4.0).max(120.0))
                .show(ui, |ui| {
                let mut delete_idx: Option<usize> = None;
                let mut edit_idx: Option<usize> = None;
                let mut click_idx: Option<usize> = None;

                for (i, m) in macros.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let edit_w = 64.0;
                        let del_w = 76.0;
                        let row_w = (ui.available_width() - edit_w - del_w - 16.0).max(120.0);
                        let (row_rect, row_resp) =
                            ui.allocate_exact_size(Vec2::new(row_w, 36.0), Sense::click_and_drag());
                        hand_on_hover(&row_resp);
                        let hov_t = ui.ctx().animate_bool_with_time(
                            row_resp.id.with("mac_hov"),
                            row_resp.hovered(),
                            0.10,
                        );
                        ui.painter().rect_filled(
                            row_rect,
                            Rounding::same(12.0),
                            color_lerp(p.surface_container_low, p.surface_container_high, hov_t),
                        );
                        let name_clip = row_rect.shrink2(Vec2::new(8.0, 0.0));
                        ui.painter().with_clip_rect(name_clip).text(
                            Pos2::new(row_rect.left() + 12.0, row_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            &m.name,
                            font_medium(12.5),
                            p.on_surface,
                        );
                        if row_resp.clicked() {
                            click_idx = Some(i);
                        }
                        if row_resp.drag_started() {
                            state.drag_payload = Some(DragPayload {
                                key_name: m.name.clone(),
                                key_type: 112,
                                code1: i as u8,
                                code2: m.cycle.unwrap_or(1),
                                code3: m.macro_type.max(0) as u8,
                            });
                        }

                        if ui
                            .add(m3_secondary_button("Edit", Vec2::new(edit_w, 30.0)))
                            .clicked()
                        {
                            edit_idx = Some(i);
                        }
                        if ui
                            .add(m3_danger_button("Delete", Vec2::new(del_w, 30.0)))
                            .clicked()
                        {
                            delete_idx = Some(i);
                        }
                    });
                    ui.add_space(4.0);
                }

                if let Some(i) = click_idx {
                    if let Some(sel) = state.sel_key_index {
                        let m = &macros[i];
                        let payload = DragPayload {
                            key_name: m.name.clone(),
                            key_type: 112,
                            code1: i as u8,
                            code2: m.cycle.unwrap_or(1),
                            code3: m.macro_type.max(0) as u8,
                        };
                        assign_key_to_index(sel, payload, mouse_keys, toasts, action);
                    }
                }
                if let Some(i) = edit_idx {
                    let m = macros[i].clone();
                    let name = m.name.clone();
                    state.macro_editor = MacroEditorMode::Editing {
                        macro_idx: Some(i),
                        draft: m,
                        saved_once: false,
                        editing_name: false,
                        name_buf: name,
                        use_standard_delay: true,
                        standard_delay: 50,
                        standard_delay_buf: "50".into(),
                        recording: false,
                        prev_mods: (false, false, false),
                        last_event_time: None,
                        editing_action_idx: None,
                        delay_edit_buf: String::new(),
                        insert_menu_idx: None,
                        show_reset_confirm: false,
                        show_exit_confirm: false,
                    };
                }
                if let Some(i) = delete_idx {
                    macros.remove(i);
                    *action = KeysTabAction::MacroDeleted(i);
                }
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_category_list(
    ui: &mut egui::Ui,
    categories: &[KeyCategory],
    open_flags: &mut [bool],
    translate_names: bool,
    show_desc: bool,
    query: &str,
    sel_key_index: Option<usize>,
    selected_item_key: &mut Option<String>,
    drag_payload: &mut Option<DragPayload>,
    mouse_keys: &mut [MouseKey],
    toasts: &mut ToastManager,
    action: &mut KeysTabAction,
) {
    let p = palette();
    egui::ScrollArea::vertical()
        .max_height((ui.available_height() - 4.0).max(120.0))
        .show(ui, |ui| {
        for (cat_idx, cat) in categories.iter().enumerate() {
            let matching_items: Vec<(usize, &crate::models::KeyCodeEntry)> = cat
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    if query.is_empty() {
                        return true;
                    }
                    let label = if translate_names {
                        tr(item.name)
                    } else {
                        item.name
                    };
                    let desc = if show_desc && !item.desc.is_empty() {
                        tr(item.desc)
                    } else {
                        ""
                    };
                    label.to_lowercase().contains(query) || desc.to_lowercase().contains(query)
                })
                .collect();

            if matching_items.is_empty() {
                continue;
            }

            ui.horizontal(|ui| {
                let title = tr(cat.name);
                let arrow = if open_flags[cat_idx] || !query.is_empty() {
                    "v"
                } else {
                    ">"
                };
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
                if query.is_empty() {
                    hand_on_hover(&resp);
                }
                ui.painter().text(
                    Pos2::new(rect.left() + 4.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    title.to_uppercase(),
                    font_medium(11.5),
                    p.on_surface_variant,
                );
                ui.painter().text(
                    Pos2::new(rect.right() - 8.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    arrow,
                    font_medium(11.5),
                    p.on_surface_variant,
                );
                if resp.clicked() && query.is_empty() {
                    open_flags[cat_idx] = !open_flags[cat_idx];
                }
            });

            if open_flags[cat_idx] || !query.is_empty() {
                for (item_idx, item) in matching_items {
                    let key_id = format!("{}-{cat_idx}-{item_idx}", cat.name);
                    let is_sel = selected_item_key.as_deref() == Some(&key_id);
                    let row_h = if show_desc { 38.0 } else { 32.0 };
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_h),
                        Sense::click_and_drag(),
                    );
                    let hov_t = ui.ctx().animate_bool_with_time(
                        resp.id.with("cat_hov"),
                        resp.hovered(),
                        0.08,
                    );
                    let bg = if is_sel {
                        p.primary_container
                    } else if hov_t > 0.01 {
                        color_lerp(Color32::TRANSPARENT, p.surface_container_high, hov_t)
                    } else {
                        Color32::TRANSPARENT
                    };
                    if bg != Color32::TRANSPARENT {
                        ui.painter().rect_filled(rect, Rounding::same(10.0), bg);
                    }
                    let label = if translate_names {
                        tr(item.name)
                    } else {
                        item.name
                    };
                    ui.painter().text(
                        Pos2::new(rect.left() + 12.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        font_regular(12.5),
                        if is_sel {
                            p.on_primary_container
                        } else {
                            p.on_surface
                        },
                    );
                    if show_desc && !item.desc.is_empty() {
                        ui.painter().text(
                            Pos2::new(rect.right() - 12.0, rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            tr(item.desc),
                            font_regular(11.0),
                            p.on_surface_variant,
                        );
                    }

                    hand_on_hover(&resp);
                    if resp.clicked() {
                        *selected_item_key = Some(key_id);
                        if let Some(sel) = sel_key_index {
                            assign_key_to_index(
                                sel,
                                DragPayload {
                                    key_name: item.name.to_string(),
                                    key_type: item.key_type,
                                    code1: item.code1,
                                    code2: item.code2,
                                    code3: item.code3,
                                },
                                mouse_keys,
                                toasts,
                                action,
                            );
                        }
                    }

                    if resp.drag_started() {
                        *drag_payload = Some(DragPayload {
                            key_name: item.name.to_string(),
                            key_type: item.key_type,
                            code1: item.code1,
                            code2: item.code2,
                            code3: item.code3,
                        });
                    }
                }
                ui.add_space(6.0);
            }
        }
    });
}

fn render_macro_overlay(
    ui: &mut egui::Ui,
    state: &mut KeysTabState,
    mouse_keys: &mut [MouseKey],
    macros: &mut Vec<Macro>,
    has_macro_type4: bool,
    toasts: &mut ToastManager,
    action: &mut KeysTabAction,
) {
    if matches!(state.macro_editor, MacroEditorMode::Closed) {
        return;
    }

    let p = palette();
    let screen_rect = ui.ctx().screen_rect();
    egui::Area::new(egui::Id::new("macro_fullscreen_overlay"))
        .fixed_pos(screen_rect.min)
        .order(egui::Order::Middle)
        .show(ui.ctx(), |ui| {
            ui.set_min_size(screen_rect.size());
            ui.painter()
                .rect_filled(screen_rect, Rounding::ZERO, p.overlay_scrim);

            let mut pending_mode: Option<MacroEditorMode> = None;
            let mut pending_id_gen = state.next_action_id;
            let stop_rect = state.stop_record_rect;
            let mut next_stop_rect = stop_rect;

            match &mut state.macro_editor {
                MacroEditorMode::Closed => {}
                MacroEditorMode::CreatingName { name } => {
                    child_ui(ui, screen_rect, |ui| {
                        ui.add_space(24.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add_space(32.0);
                                if ui
                                    .add(m3_secondary_button(
                                        tr("exitMacro"),
                                        Vec2::new(104.0, 38.0),
                                    ))
                                    .clicked()
                                {
                                    pending_mode = Some(MacroEditorMode::Closed);
                                }
                            });
                        });

                        ui.add_space((screen_rect.height() * 0.24).max(40.0));
                        let mut submit = false;

                        ui.vertical_centered(|ui| {
                            m3_card_frame().show(ui, |ui| {
                                ui.set_width(440.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(display_text("Name Your Macro", 18.5, p.on_surface));
                                    ui.add_space(14.0);
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(name)
                                            .hint_text(tr("macroName"))
                                            .char_limit(20)
                                            .horizontal_align(egui::Align::Center)
                                            .margin(egui::Margin::symmetric(14.0, 10.0))
                                            .desired_width(360.0)
                                            .font(font_medium(18.0)),
                                    );
                                    resp.request_focus();
                                    let trimmed = name.trim();
                                    let dup = !trimmed.is_empty()
                                        && macros
                                            .iter()
                                            .any(|m| m.name.eq_ignore_ascii_case(trimmed));
                                    let valid = !trimmed.is_empty() && !dup;
                                    ui.add_space(10.0);
                                    if dup {
                                        ui.label(body_text(tr("haveSameName"), 12.5, p.danger));
                                    } else {
                                        ui.label(body_text(
                                            &format!(
                                                "{}/20  |  Enter name to continue",
                                                name.chars().count()
                                            ),
                                            12.5,
                                            p.on_surface_variant,
                                        ));
                                    }
                                    ui.add_space(16.0);
                                    if ui
                                        .add_enabled(
                                            valid,
                                            m3_filled_button("Continue", Vec2::new(148.0, 38.0)),
                                        )
                                        .clicked()
                                    {
                                        submit = true;
                                    }
                                });
                            });

                            let chosen = name.trim().to_string();
                            let valid = !chosen.is_empty()
                                && !macros
                                    .iter()
                                    .any(|m| m.name.eq_ignore_ascii_case(&chosen));
                            if ui.input(|i| i.key_pressed(egui::Key::Enter)) && valid {
                                submit = true;
                            }
                            if submit && valid {
                                pending_mode = Some(MacroEditorMode::CreatingType { name: chosen });
                            }
                        });
                    });
                }
                MacroEditorMode::CreatingType { name } => {
                    let chosen_name = name.clone();
                    let mut picked_type: Option<i32> = None;
                    child_ui(ui, screen_rect, |ui| {
                        ui.add_space(24.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add_space(32.0);
                                if ui
                                    .add(m3_secondary_button(
                                        tr("exitMacro"),
                                        Vec2::new(104.0, 38.0),
                                    ))
                                    .clicked()
                                {
                                    pending_mode = Some(MacroEditorMode::Closed);
                                }
                            });
                        });

                        let mut types = vec![(
                            2,
                            "Hold",
                            "cycleWhileHolding",
                            "cycleWhileHoldingTip",
                        )];
                        if has_macro_type4 {
                            types.push((
                                4,
                                "Same",
                                "loopSameKeysPressed",
                                "loopSameKeysPressedTip",
                            ));
                        }
                        types.push((
                            3,
                            "Any",
                            "loopOtherKeysPressed",
                            "loopOtherKeysPressedTip",
                        ));
                        types.push((0, "1x", "cyclicRepetition", "onceMacro"));

                        let gap = 18.0;
                        let count = types.len();
                        let card_w = ((screen_rect.width() - 96.0 - (count - 1) as f32 * gap)
                            / count as f32)
                            .clamp(204.0, 248.0);
                        let card_h = 204.0;
                        let total_w = count as f32 * card_w + (count - 1) as f32 * gap;
                        let start_x = screen_rect.center().x - total_w * 0.5;
                        let heading_h = 34.0;
                        let sub_h = 20.0;
                        let header_to_cards = 32.0;
                        let group_h = heading_h + 8.0 + sub_h + header_to_cards + card_h;
                        let heading_y = (screen_rect.center().y - group_h * 0.5).max(88.0);
                        let sub_y = heading_y + heading_h + 8.0;
                        let cards_y = sub_y + sub_h + header_to_cards;

                        ui.painter().text(
                            Pos2::new(screen_rect.center().x, heading_y + heading_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            tr("selectMacroType"),
                            crate::ui::theme::font_bold(22.0),
                            p.on_surface,
                        );
                        ui.painter().text(
                            Pos2::new(screen_rect.center().x, sub_y + sub_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            "Select how the macro behaves when you press the assigned button.",
                            font_regular(13.0),
                            p.on_surface_variant,
                        );

                        for (i, (t_val, sym, title_k, tip_k)) in types.into_iter().enumerate() {
                            let card_r = Rect::from_min_size(
                                Pos2::new(start_x + (i as f32) * (card_w + gap), cards_y),
                                Vec2::new(card_w, card_h),
                            );
                            let card_resp = ui.interact(
                                card_r,
                                ui.make_persistent_id(("mt_card", i)),
                                Sense::click(),
                            );
                            let hov_t = ui.ctx().animate_bool_with_time(
                                card_resp.id.with("mt_hov"),
                                card_resp.hovered(),
                                0.14,
                            );
                            let draw_r = card_r.translate(Vec2::new(0.0, -5.0 * hov_t));
                            ui.painter().rect(
                                draw_r,
                                Rounding::same(22.0),
                                color_lerp(
                                    p.surface_container,
                                    p.surface_container_high,
                                    hov_t * 0.65,
                                ),
                                Stroke::new(
                                    1.0 + 1.0 * hov_t,
                                    color_lerp(p.outline_variant, p.primary, hov_t),
                                ),
                            );

                            // Centered pill badge (no awkward font-justification ever)
                            let badge_w = 88.0;
                            let badge_h = 38.0;
                            let badge_r = Rect::from_center_size(
                                Pos2::new(draw_r.center().x, draw_r.top() + 50.0),
                                Vec2::new(badge_w, badge_h),
                            );
                            ui.painter().rect_filled(
                                badge_r,
                                Rounding::same(badge_h * 0.5),
                                color_lerp(p.surface_container_high, p.primary, hov_t),
                            );
                            ui.painter().text(
                                badge_r.center(),
                                egui::Align2::CENTER_CENTER,
                                sym,
                                crate::ui::theme::font_bold(14.0),
                                color_lerp(p.on_surface, p.on_primary, hov_t),
                            );

                            // Crisp single-line / centered title (never justified)
                            let text_max_w = (card_w - 40.0).max(120.0);
                            let mut title_job = egui::text::LayoutJob::simple(
                                tr(title_k).to_string(),
                                font_medium(14.5),
                                p.on_surface,
                                text_max_w,
                            );
                            title_job.halign = egui::Align::Center;
                            let title_galley = ui.painter().layout_job(title_job);
                            let title_pos = Pos2::new(draw_r.center().x, draw_r.top() + 98.0);
                            ui.painter().galley(title_pos, title_galley, p.on_surface);

                            // Centered multi-line description with natural word spacing
                            let mut tip_job = egui::text::LayoutJob::simple(
                                tr(tip_k).to_string(),
                                font_regular(12.5),
                                p.on_surface_variant,
                                text_max_w,
                            );
                            tip_job.halign = egui::Align::Center;
                            let tip_galley = ui.painter().layout_job(tip_job);
                            let tip_pos = Pos2::new(draw_r.center().x, draw_r.top() + 130.0);
                            ui.painter()
                                .galley(tip_pos, tip_galley, p.on_surface_variant);

                            hand_on_hover(&card_resp);
                            if card_resp.clicked() {
                                picked_type = Some(t_val);
                            }
                        }
                    });

                    if let Some(mtype) = picked_type {
                        pending_mode = Some(MacroEditorMode::Editing {
                            macro_idx: None,
                            draft: Macro {
                                name: chosen_name.clone(),
                                macro_type: mtype,
                                actions: Vec::new(),
                                cycle: Some(1),
                            },
                            saved_once: false,
                            editing_name: false,
                            name_buf: chosen_name,
                            use_standard_delay: true,
                            standard_delay: 50,
                            standard_delay_buf: "50".into(),
                            recording: false,
                            prev_mods: (false, false, false),
                            last_event_time: None,
                            editing_action_idx: None,
                            delay_edit_buf: String::new(),
                            insert_menu_idx: None,
                            show_reset_confirm: false,
                            show_exit_confirm: false,
                        });
                    }
                }
                MacroEditorMode::Editing {
                    macro_idx,
                    draft,
                    saved_once,
                    editing_name,
                    name_buf,
                    use_standard_delay,
                    standard_delay,
                    standard_delay_buf,
                    recording,
                    prev_mods,
                    last_event_time,
                    editing_action_idx,
                    delay_edit_buf,
                    insert_menu_idx,
                    show_reset_confirm,
                    show_exit_confirm,
                } => {
                    let mut close_now = false;
                    let mut save_now = false;
                    let mut new_action_to_append: Vec<MacroAction> = Vec::new();

                    if *recording {
                        let now = Instant::now();
                        let prev = last_event_time.unwrap_or(now);
                        let delta_ms = if *use_standard_delay {
                            *standard_delay
                        } else {
                            now.duration_since(prev).as_millis().max(1) as u32
                        };

                        let had_existing = !draft.actions.is_empty();
                        let mut push_rec = |action_type: u8, web_code: &str, act_str: &str| {
                            if had_existing || !new_action_to_append.is_empty() {
                                let id = format!("act_{pending_id_gen}");
                                pending_id_gen += 1;
                                new_action_to_append.push(MacroAction {
                                    id,
                                    action_type: 2,
                                    web_code: String::new(),
                                    action: String::new(),
                                    delay: delta_ms,
                                });
                            }
                            let id = format!("act_{pending_id_gen}");
                            pending_id_gen += 1;
                            new_action_to_append.push(MacroAction {
                                id,
                                action_type,
                                web_code: web_code.to_string(),
                                action: act_str.to_string(),
                                delay: 0,
                            });
                        };

                        ui.input(|inp| {
                            for ev in &inp.events {
                                match ev {
                                    egui::Event::Key {
                                        key,
                                        pressed,
                                        repeat,
                                        ..
                                    } => {
                                        if *repeat {
                                            continue;
                                        }
                                        if let Some(wc) = egui_key_to_web_code(*key) {
                                            push_rec(
                                                1,
                                                wc,
                                                if *pressed { "keydown" } else { "keyup" },
                                            );
                                        }
                                    }
                                    egui::Event::PointerButton {
                                        pos,
                                        button,
                                        pressed,
                                        ..
                                    } => {
                                        if stop_rect.is_some_and(|r| r.contains(*pos)) {
                                            continue;
                                        }
                                        let m_code = match button {
                                            egui::PointerButton::Primary => "0",
                                            egui::PointerButton::Middle => "1",
                                            egui::PointerButton::Secondary => "2",
                                            egui::PointerButton::Extra1 => "3",
                                            egui::PointerButton::Extra2 => "4",
                                        };
                                        push_rec(
                                            3,
                                            m_code,
                                            if *pressed { "mousedown" } else { "mouseup" },
                                        );
                                    }
                                    _ => {}
                                }
                            }

                            let mods = (
                                inp.modifiers.ctrl,
                                inp.modifiers.shift,
                                inp.modifiers.alt,
                            );
                            for (was, is, wc) in [
                                (prev_mods.0, mods.0, "ControlLeft"),
                                (prev_mods.1, mods.1, "ShiftLeft"),
                                (prev_mods.2, mods.2, "AltLeft"),
                            ] {
                                if was != is {
                                    push_rec(1, wc, if is { "keydown" } else { "keyup" });
                                }
                            }
                            *prev_mods = mods;
                        });

                        if !new_action_to_append.is_empty() {
                            *last_event_time = Some(now);
                            draft.actions.extend(new_action_to_append);
                        }
                    }

                    child_ui(ui, screen_rect, |ui| {
                        // Top bar
                        egui::Frame::none()
                            .fill(p.surface_container_low)
                            .inner_margin(egui::Margin::symmetric(36.0, 14.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if *editing_name {
                                        ui.add(
                                            egui::TextEdit::singleline(name_buf)
                                                .char_limit(20)
                                                .margin(egui::Margin::symmetric(10.0, 6.0))
                                                .font(font_medium(16.5)),
                                        );
                                        if ui
                                            .add(m3_filled_button("OK", Vec2::new(56.0, 30.0)))
                                            .clicked()
                                        {
                                            if !name_buf.trim().is_empty() {
                                                draft.name = name_buf.trim().to_string();
                                            }
                                            *editing_name = false;
                                        }
                                        if ui
                                            .add(m3_outlined_button("x", Vec2::new(34.0, 30.0)))
                                            .clicked()
                                        {
                                            *name_buf = draft.name.clone();
                                            *editing_name = false;
                                        }
                                    } else {
                                        ui.label(display_text(&draft.name, 18.5, p.on_surface));
                                        ui.label(body_text(
                                            &format!("{}/20", draft.name.chars().count()),
                                            12.5,
                                            p.on_surface_variant,
                                        ));
                                        if !*recording
                                            && ui
                                                .add(m3_secondary_button(
                                                    "Edit",
                                                    Vec2::new(56.0, 28.0),
                                                ))
                                                .clicked()
                                        {
                                            *name_buf = draft.name.clone();
                                            *editing_name = true;
                                        }
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add_enabled(
                                                    !*recording,
                                                    m3_outlined_button(
                                                        tr("exitMacro"),
                                                        Vec2::new(100.0, 36.0),
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                if *saved_once {
                                                    close_now = true;
                                                } else {
                                                    *show_exit_confirm = true;
                                                }
                                            }

                                            if ui
                                                .add_enabled(
                                                    !*recording,
                                                    m3_secondary_button(
                                                        tr("reset"),
                                                        Vec2::new(84.0, 36.0),
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                *show_reset_confirm = true;
                                            }

                                            if ui
                                                .add_enabled(
                                                    !*recording,
                                                    m3_filled_button(
                                                        tr("save"),
                                                        Vec2::new(92.0, 36.0),
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                save_now = true;
                                                *saved_once = true;
                                                toasts.push(
                                                    tr("saveSuccess"),
                                                    None,
                                                    ToastKind::Success,
                                                );
                                            }
                                        },
                                    );
                                });
                            });

                        // Sub-bar: Mode + Standard delay
                        egui::Frame::none()
                            .fill(p.surface)
                            .stroke(Stroke::new(1.0_f32, p.outline_variant))
                            .inner_margin(egui::Margin::symmetric(36.0, 12.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(medium_text("Mode:", 13.0, p.on_surface_variant));
                                    let mut types = vec![(2, "Hold", "cycleWhileHolding")];
                                    if has_macro_type4 {
                                        types.push((4, "Same Key", "loopSameKeysPressed"));
                                    }
                                    types.push((3, "Any Key", "loopOtherKeysPressed"));
                                    types.push((0, "1x Once", "cyclicRepetition"));

                                    for (tv, lbl, tip) in types {
                                        let sel = draft.macro_type == tv;
                                        let b = ClickButton(
                                            egui::Button::new(medium_text(
                                                lbl,
                                                12.5,
                                                if sel {
                                                    p.on_primary_container
                                                } else {
                                                    p.on_surface
                                                },
                                            ))
                                            .fill(if sel {
                                                p.primary_container
                                            } else {
                                                p.surface_container
                                            })
                                            .stroke(if sel {
                                                Stroke::new(1.0_f32, p.primary)
                                            } else {
                                                Stroke::new(1.0_f32, p.outline_variant)
                                            })
                                            .rounding(Rounding::same(16.0))
                                            .min_size(Vec2::new(88.0, 32.0)),
                                        );
                                        if ui
                                            .add_enabled(!*recording, b)
                                            .on_hover_text(tr(tip))
                                            .clicked()
                                        {
                                            draft.macro_type = tv;
                                        }
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(body_text("ms", 13.0, p.on_surface_variant));
                                            if *use_standard_delay {
                                                let te = egui::TextEdit::singleline(
                                                    standard_delay_buf,
                                                )
                                                .margin(egui::Margin::symmetric(10.0, 6.0))
                                                .desired_width(64.0);
                                                let te_resp = ui.add_enabled(!*recording, te);
                                                if te_resp.changed() {
                                                    if let Ok(v) =
                                                        standard_delay_buf.trim().parse::<u32>()
                                                    {
                                                        *standard_delay = v.clamp(1, 16000);
                                                    }
                                                }
                                                if te_resp.lost_focus() {
                                                    *standard_delay_buf =
                                                        standard_delay.to_string();
                                                }
                                            } else {
                                                ui.label(body_text(
                                                    "Live",
                                                    12.5,
                                                    p.on_surface_variant,
                                                ));
                                            }
                                            ui.label(medium_text(
                                                tr("standardDelay"),
                                                13.0,
                                                p.on_surface,
                                            ));
                                            ui.add_enabled_ui(!*recording, |ui| {
                                                m3_switch(ui, use_standard_delay);
                                            });
                                        },
                                    );
                                });
                            });

                        // Action list + Record button
                        egui::ScrollArea::vertical()
                            .max_height((screen_rect.height() - 148.0).max(200.0))
                            .show(ui, |ui| {
                                ui.add_space(24.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(36.0);
                                    let mut remove_idx: Option<usize> = None;
                                    let mut swap_pair: Option<(usize, usize)> = None;
                                    let mut insert_req: Option<(usize, u8)> = None;

                                    let len = draft.actions.len();
                                    for idx in 0..len {
                                        let act = &mut draft.actions[idx];
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                if idx > 0 && !*recording {
                                                    let left_r = ui.small_button("<");
                                                    hand_on_hover(&left_r);
                                                    if left_r.clicked() {
                                                        swap_pair = Some((idx, idx - 1));
                                                    }
                                                }

                                                match act.action_type {
                                                    1 => {
                                                        let lbl = web_code_label(&act.web_code);
                                                        let display = if lbl.is_empty() {
                                                            if act.web_code.is_empty() {
                                                                "Key"
                                                            } else {
                                                                &act.web_code
                                                            }
                                                        } else {
                                                            lbl
                                                        };
                                                        let dir = if act.action == "keydown" {
                                                            "Down"
                                                        } else {
                                                            "Up"
                                                        };
                                                        let btn = egui::Button::new(medium_text(
                                                            &format!("{display} {dir}"),
                                                            13.0,
                                                            p.on_surface,
                                                        ))
                                                        .fill(p.surface_container)
                                                        .stroke(Stroke::new(
                                                            if *editing_action_idx == Some(idx) {
                                                                1.5_f32
                                                            } else {
                                                                1.0_f32
                                                            },
                                                            if *editing_action_idx == Some(idx) {
                                                                p.primary
                                                            } else {
                                                                p.outline_variant
                                                            },
                                                        ))
                                                        .rounding(Rounding::same(14.0))
                                                        .min_size(Vec2::new(72.0, 44.0));
                                                        let r = ui.add(ClickButton(btn));
                                                        if r.clicked() {
                                                            *editing_action_idx = Some(idx);
                                                        }
                                                        if r.secondary_clicked() {
                                                            act.action = if act.action == "keydown"
                                                            {
                                                                "keyup".into()
                                                            } else {
                                                                "keydown".into()
                                                            };
                                                        }
                                                        if *editing_action_idx == Some(idx) {
                                                            ui.input(|inp| {
                                                                for ev in &inp.events {
                                                                    if let egui::Event::Key {
                                                                        key,
                                                                        pressed: true,
                                                                        ..
                                                                    } = ev
                                                                    {
                                                                        if let Some(wc) =
                                                                            egui_key_to_web_code(
                                                                                *key,
                                                                            )
                                                                        {
                                                                            act.web_code =
                                                                                wc.to_string();
                                                                            *editing_action_idx =
                                                                                None;
                                                                        }
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    }
                                                    3 => {
                                                        let m_lbl = match act.web_code.as_str() {
                                                            "0" => "LMB",
                                                            "1" => "MMB",
                                                            "2" => "RMB",
                                                            "3" => "Back",
                                                            "4" => "Fwd",
                                                            _ => "Mouse",
                                                        };
                                                        let dir = if act.action == "mousedown" {
                                                            "Down"
                                                        } else {
                                                            "Up"
                                                        };
                                                        let btn = egui::Button::new(medium_text(
                                                            &format!("{m_lbl} {dir}"),
                                                            13.0,
                                                            p.on_surface,
                                                        ))
                                                        .fill(p.surface_container)
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            p.outline_variant,
                                                        ))
                                                        .rounding(Rounding::same(14.0))
                                                        .min_size(Vec2::new(72.0, 44.0));
                                                        let r = ui.add(ClickButton(btn));
                                                        if r.clicked() {
                                                            act.web_code =
                                                                match act.web_code.as_str() {
                                                                    "0" => "2",
                                                                    "2" => "1",
                                                                    "1" => "3",
                                                                    "3" => "4",
                                                                    _ => "0",
                                                                }
                                                                .into();
                                                        }
                                                        if r.secondary_clicked() {
                                                            act.action =
                                                                if act.action == "mousedown" {
                                                                    "mouseup".into()
                                                                } else {
                                                                    "mousedown".into()
                                                                };
                                                        }
                                                    }
                                                    _ => {
                                                        if *editing_action_idx == Some(idx) {
                                                            let te = ui.add(
                                                                egui::TextEdit::singleline(
                                                                    delay_edit_buf,
                                                                )
                                                                .margin(egui::Margin::symmetric(
                                                                    10.0, 6.0,
                                                                ))
                                                                .desired_width(64.0),
                                                            );
                                                            te.request_focus();
                                                            if te.lost_focus()
                                                                || ui.input(|i| {
                                                                    i.key_pressed(egui::Key::Enter)
                                                                })
                                                            {
                                                                if let Ok(v) = delay_edit_buf
                                                                    .trim()
                                                                    .parse::<u32>()
                                                                {
                                                                    act.delay = v.clamp(1, 16000);
                                                                }
                                                                *editing_action_idx = None;
                                                            }
                                                        } else {
                                                            let btn =
                                                                egui::Button::new(medium_text(
                                                                    &format!("{}ms", act.delay),
                                                                    12.5,
                                                                    p.on_surface_variant,
                                                                ))
                                                                .fill(p.surface_container_high)
                                                                .stroke(Stroke::new(
                                                                    1.0_f32,
                                                                    p.outline_variant,
                                                                ))
                                                                .rounding(Rounding::same(22.0))
                                                                .min_size(Vec2::new(68.0, 44.0));
                                                            if ui.add(ClickButton(btn)).clicked() {
                                                                *delay_edit_buf =
                                                                    act.delay.to_string();
                                                                *editing_action_idx = Some(idx);
                                                            }
                                                        }
                                                    }
                                                }

                                                if !*recording {
                                                    let del_r = ui.small_button("x");
                                                    hand_on_hover(&del_r);
                                                    if del_r.clicked() {
                                                        remove_idx = Some(idx);
                                                    }
                                                    let add_r = ui.small_button("+");
                                                    hand_on_hover(&add_r);
                                                    if add_r.clicked() {
                                                        *insert_menu_idx =
                                                            if *insert_menu_idx == Some(idx) {
                                                                None
                                                            } else {
                                                                Some(idx)
                                                            };
                                                    }
                                                }
                                                if idx + 1 < len && !*recording {
                                                    let right_r = ui.small_button(">");
                                                    hand_on_hover(&right_r);
                                                    if right_r.clicked() {
                                                        swap_pair = Some((idx, idx + 1));
                                                    }
                                                }
                                            });

                                            if *insert_menu_idx == Some(idx) {
                                                ui.horizontal(|ui| {
                                                    let m_r = ui.small_button("Mouse");
                                                    hand_on_hover(&m_r);
                                                    if m_r.clicked() {
                                                        insert_req = Some((idx + 1, 3));
                                                        *insert_menu_idx = None;
                                                    }
                                                    let k_r = ui.small_button("Key");
                                                    hand_on_hover(&k_r);
                                                    if k_r.clicked() {
                                                        insert_req = Some((idx + 1, 1));
                                                        *insert_menu_idx = None;
                                                    }
                                                    let d_r = ui.small_button("Delay");
                                                    hand_on_hover(&d_r);
                                                    if d_r.clicked() {
                                                        insert_req = Some((idx + 1, 2));
                                                        *insert_menu_idx = None;
                                                    }
                                                });
                                            }
                                        });
                                        ui.add_space(8.0);
                                    }

                                    if let Some((a, b)) = swap_pair {
                                        draft.actions.swap(a, b);
                                    }
                                    if let Some(i) = remove_idx {
                                        draft.actions.remove(i);
                                    }
                                    if let Some((pos, kind)) = insert_req {
                                        let id = format!("act_{pending_id_gen}");
                                        pending_id_gen += 1;
                                        let new_act = match kind {
                                            1 => MacroAction {
                                                id,
                                                action_type: 1,
                                                web_code: "KeyA".into(),
                                                action: "keydown".into(),
                                                delay: 0,
                                            },
                                            3 => MacroAction {
                                                id,
                                                action_type: 3,
                                                web_code: "0".into(),
                                                action: "mousedown".into(),
                                                delay: 0,
                                            },
                                            _ => MacroAction {
                                                id,
                                                action_type: 2,
                                                web_code: String::new(),
                                                action: "time".into(),
                                                delay: 50,
                                            },
                                        };
                                        draft.actions.insert(pos, new_act);
                                    }

                                    let rec_label = if *recording {
                                        tr("stopRecording")
                                    } else if draft.actions.is_empty() {
                                        tr("startRecording")
                                    } else {
                                        tr("continueRecording")
                                    };
                                    let rec_btn = if *recording {
                                        m3_danger_button(rec_label, Vec2::new(164.0, 44.0))
                                    } else {
                                        m3_filled_button(rec_label, Vec2::new(164.0, 44.0))
                                    };
                                    let rec_resp = ui.add(rec_btn);
                                    next_stop_rect = if *recording {
                                        Some(rec_resp.rect)
                                    } else {
                                        None
                                    };
                                    if rec_resp.clicked() {
                                        *recording = !*recording;
                                        if *recording {
                                            *last_event_time = Some(Instant::now());
                                            *prev_mods = ui.input(|i| {
                                                (i.modifiers.ctrl, i.modifiers.shift, i.modifiers.alt)
                                            });
                                            next_stop_rect = Some(rec_resp.rect);
                                        } else {
                                            *prev_mods = (false, false, false);
                                        }
                                    }
                                });
                            });
                    });

                    if *show_reset_confirm {
                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            *show_reset_confirm = false;
                        }
                        egui::Window::new(tr("reset"))
                            .collapsible(false)
                            .resizable(false)
                            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                            .fixed_size(Vec2::new(380.0, 150.0))
                            .show(ui.ctx(), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.label(body_text(tr("resetMarco"), 13.5, p.on_surface));
                                    ui.add_space(18.0);
                                    centered_modal_buttons(ui, 202.0, |ui| {
                                        if ui
                                            .add(m3_secondary_button(
                                                tr("cancel"),
                                                Vec2::new(96.0, 36.0),
                                            ))
                                            .clicked()
                                        {
                                            *show_reset_confirm = false;
                                        }
                                        if ui
                                            .add(m3_danger_button(
                                                tr("reset"),
                                                Vec2::new(96.0, 36.0),
                                            ))
                                            .clicked()
                                        {
                                            draft.actions.clear();
                                            *show_reset_confirm = false;
                                            toasts.push(
                                                tr("haveReset"),
                                                None,
                                                ToastKind::Success,
                                            );
                                        }
                                    });
                                });
                            });
                    }

                    if *show_exit_confirm {
                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            *show_exit_confirm = false;
                        }
                        egui::Window::new(tr("tips"))
                            .collapsible(false)
                            .resizable(false)
                            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                            .fixed_size(Vec2::new(400.0, 155.0))
                            .show(ui.ctx(), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.label(body_text(tr("isSave"), 13.5, p.on_surface));
                                    ui.add_space(18.0);
                                    centered_modal_buttons(ui, 320.0, |ui| {
                                        if ui
                                            .add(m3_filled_button(
                                                tr("saveExit"),
                                                Vec2::new(112.0, 36.0),
                                            ))
                                            .clicked()
                                        {
                                            save_now = true;
                                            close_now = true;
                                            *show_exit_confirm = false;
                                            toasts.push(
                                                tr("saveSuccess"),
                                                None,
                                                ToastKind::Success,
                                            );
                                        }
                                        if ui
                                            .add(m3_secondary_button(
                                                tr("directExit"),
                                                Vec2::new(100.0, 36.0),
                                            ))
                                            .clicked()
                                        {
                                            close_now = true;
                                            *show_exit_confirm = false;
                                        }
                                        if ui
                                            .add(m3_outlined_button(
                                                tr("cancel"),
                                                Vec2::new(88.0, 36.0),
                                            ))
                                            .clicked()
                                        {
                                            *show_exit_confirm = false;
                                        }
                                    });
                                });
                            });
                    }

                    if save_now {
                        if let Some(idx) = *macro_idx {
                            if idx < macros.len() {
                                macros[idx] = draft.clone();
                            }
                        } else {
                            macros.push(draft.clone());
                            *macro_idx = Some(macros.len() - 1);
                        }
                        for mk in mouse_keys.iter_mut() {
                            if mk.key_type == 112 && (mk.code1 as usize) < macros.len() {
                                mk.key_name = resolve_key_display_name(
                                    mk.key_type,
                                    mk.code1,
                                    mk.code2,
                                    mk.code3,
                                    macros,
                                );
                                mk.code3 = macros[mk.code1 as usize].macro_type.max(0) as u8;
                            }
                        }
                        *action = KeysTabAction::MacrosUpdated;
                    }

                    if close_now {
                        pending_mode = Some(MacroEditorMode::Closed);
                    }
                }
            }
            state.next_action_id = pending_id_gen;
            state.stop_record_rect = next_stop_rect;
            if let Some(next_mode) = pending_mode {
                state.macro_editor = next_mode;
            }
        });
}
