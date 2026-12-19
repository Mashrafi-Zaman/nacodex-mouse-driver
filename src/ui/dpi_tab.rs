use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::models::{MouseConfig, MouseModelSpec, DEFAULT_DPI_GROUPS};
use crate::strings::tr;
use crate::ui::theme::{
    body_text, child_ui, color_lerp, display_text, dpi_stage_color, font_bold, font_medium,
    m3_card_frame, m3_chunky_slider, m3_outlined_button, medium_text, palette,
};

pub struct DpiTabState {
    pub input_texts: [String; 6],
    pub slider_val: u32,
    pub last_synced_config: Option<MouseConfig>,
}

impl Default for DpiTabState {
    fn default() -> Self {
        Self {
            input_texts: [
                "400".into(),
                "800".into(),
                "1200".into(),
                "1600".into(),
                "2400".into(),
                "3200".into(),
            ],
            slider_val: 800,
            last_synced_config: None,
        }
    }
}

impl DpiTabState {
    pub fn sync_from_config(&mut self, cfg: &MouseConfig) {
        let vals = cfg.dpi_values();
        for (i, v) in vals.iter().enumerate() {
            self.input_texts[i] = v.to_string();
        }
        let idx = (cfg.dpi_index as usize).min(5);
        self.slider_val = vals[idx];
        self.last_synced_config = Some(cfg.clone());
    }
}

/// Returns `true` if `config` was modified and should be sent to HID + saved to profile.
pub fn render_dpi_tab(
    ui: &mut egui::Ui,
    state: &mut DpiTabState,
    model: &MouseModelSpec,
    config: &mut MouseConfig,
) -> bool {
    let p = palette();
    if state.last_synced_config.as_ref() != Some(config) {
        state.sync_from_config(config);
    }

    let mut changed = false;
    let max_dpi = model.max_dpi;
    let min_dpi: u32 = 50;
    let dpi_count = (config.dpi_count as usize).clamp(1, 6);
    let sel_idx = (config.dpi_index as usize).min(dpi_count - 1);

    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(display_text("DPI Sensitivity", 20.0, p.on_surface));
                ui.add_space(2.0);
                ui.label(body_text(tr("dpiTips"), 13.0, p.on_surface_variant));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(m3_outlined_button("Reset Defaults", Vec2::new(136.0, 38.0)))
                    .clicked()
                {
                    config.dpi_index = 1;
                    config.dpi_count = 6;
                    let defaults: [u32; 6] = [
                        DEFAULT_DPI_GROUPS[0].default_value,
                        DEFAULT_DPI_GROUPS[1].default_value,
                        DEFAULT_DPI_GROUPS[2].default_value,
                        DEFAULT_DPI_GROUPS[3].default_value,
                        DEFAULT_DPI_GROUPS[4].default_value,
                        DEFAULT_DPI_GROUPS[5].default_value,
                    ];
                    config.set_dpi_values(defaults);
                    state.sync_from_config(config);
                    changed = true;
                }
            });
        });

        ui.add_space(22.0);

        m3_card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add_space(10.0);

            // Responsive, animated stage cards
            let gap = 12.0;
            let row_avail = ui.available_width();
            let card_w = ((row_avail - (dpi_count.saturating_sub(1) as f32) * gap)
                / dpi_count as f32)
                .clamp(98.0, 144.0);
            let total_w = (dpi_count as f32) * card_w + ((dpi_count - 1) as f32) * gap;
            let side_pad = ((row_avail - total_w) * 0.5).max(0.0);

            ui.horizontal(|ui| {
                ui.add_space(side_pad);

                for i in 0..dpi_count {
                    let color = dpi_stage_color(i, p.is_dark);
                    let [r, g, b] = [color.r(), color.g(), color.b()];
                    let is_sel = i == sel_idx;

                    let (c_rect, c_resp) =
                        ui.allocate_exact_size(Vec2::new(card_w, 108.0), Sense::click());
                    let sel_t = ui
                        .ctx()
                        .animate_bool_with_time(c_resp.id.with("dpi_sel"), is_sel, 0.14);
                    let hov_t = ui
                        .ctx()
                        .animate_bool_with_time(c_resp.id.with("dpi_hov"), c_resp.hovered(), 0.10);

                    let tint_alpha = if p.is_dark { 36 } else { 26 };
                    let sel_bg = Color32::from_rgba_unmultiplied(r, g, b, tint_alpha);
                    let base_bg =
                        color_lerp(p.surface_container_high, p.surface_container_highest, hov_t * 0.5);
                    let card_bg = color_lerp(base_bg, sel_bg, sel_t);
                    let border_col = color_lerp(p.outline_variant, color, sel_t);
                    let border_w = 1.0 + 1.0 * sel_t;

                    let draw_rect = c_rect.translate(Vec2::new(0.0, -2.0 * sel_t));
                    ui.painter()
                        .rect(draw_rect, Rounding::same(18.0), card_bg, Stroke::new(border_w, border_col));

                    ui.painter().circle_filled(
                        Pos2::new(draw_rect.left() + 14.0, draw_rect.top() + 22.0),
                        5.0,
                        color,
                    );
                    ui.painter().text(
                        Pos2::new(draw_rect.left() + 24.0, draw_rect.top() + 22.0),
                        egui::Align2::LEFT_CENTER,
                        format!("Stage {}", i + 1),
                        font_medium(12.0),
                        color_lerp(p.on_surface_variant, p.on_surface, sel_t),
                    );
                    if sel_t > 0.05 && card_w >= 122.0 {
                        let pill_r = Rect::from_min_size(
                            Pos2::new(draw_rect.right() - 58.0, draw_rect.top() + 12.0),
                            Vec2::new(48.0, 20.0),
                        );
                        let alpha = (255.0 * sel_t) as u8;
                        let with_a = |c: Color32| {
                            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
                        };
                        ui.painter().rect(
                            pill_r,
                            Rounding::same(10.0),
                            with_a(p.surface_container),
                            Stroke::new(1.0_f32, with_a(p.outline_variant)),
                        );
                        ui.painter().text(
                            pill_r.center(),
                            egui::Align2::CENTER_CENTER,
                            "ACTIVE",
                            font_bold(10.0),
                            with_a(p.on_surface),
                        );
                    }

                    let val_rect = Rect::from_min_size(
                        Pos2::new(draw_rect.left() + 10.0, draw_rect.top() + 50.0),
                        Vec2::new(card_w - 20.0, 38.0),
                    );
                    child_ui(ui, val_rect, |ui| {
                        if is_sel {
                            ui.centered_and_justified(|ui| {
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut state.input_texts[i])
                                        .horizontal_align(egui::Align::Center)
                                        .frame(false)
                                        .text_color(p.on_surface)
                                        .font(font_bold(21.0)),
                                );
                                if resp.lost_focus() {
                                    if let Ok(parsed) = state.input_texts[i].trim().parse::<u32>() {
                                        apply_dpi_commit(
                                            parsed,
                                            min_dpi,
                                            max_dpi,
                                            dpi_count,
                                            sel_idx,
                                            config,
                                            state,
                                        );
                                        changed = true;
                                    } else {
                                        state.input_texts[i] = config.dpi_values()[i].to_string();
                                    }
                                }
                            });
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.label(medium_text(
                                    &config.dpi_values()[i].to_string(),
                                    18.5,
                                    p.on_surface,
                                ));
                            });
                        }
                    });

                    if c_resp.hovered() && !is_sel {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if c_resp.clicked() && !is_sel {
                        config.dpi_index = i as u8;
                        state.slider_val = config.dpi_values()[i];
                        state.last_synced_config = Some(config.clone());
                        changed = true;
                    }

                    if i + 1 < dpi_count {
                        ui.add_space(gap);
                    }
                }
            });

            ui.add_space(40.0);

            // Chunky slider aligned flush with Stage 1..N outer edges (min 480px for 1-3 stages)
            let active_color = dpi_stage_color(sel_idx, p.is_dark);
            let slider_w = total_w.max(row_avail.min(480.0));
            let slider_pad = ((row_avail - slider_w) * 0.5).max(0.0);

            ui.horizontal(|ui| {
                ui.add_space(slider_pad);
                ui.vertical(|ui| {
                    ui.set_width(slider_w);
                    let range = (max_dpi - min_dpi) as f32;
                    let usable_w = (slider_w - 8.0).max(1.0);
                    let (lbl_r, _) =
                        ui.allocate_exact_size(Vec2::new(slider_w, 24.0), Sense::hover());

                    // Center every tick label directly over the slider handle's exact x position.
                    let tick_font = font_medium(11.5);
                    let mut drawn_marks: Vec<(f32, f32, String)> = Vec::new();
                    for (m_idx, &mark) in model.slider_marks.iter().enumerate() {
                        let text = mark.to_string();
                        let text_w = ui
                            .painter()
                            .layout_no_wrap(text.clone(), tick_font.clone(), p.on_surface_variant)
                            .size()
                            .x;
                        let frac = ((mark.saturating_sub(min_dpi)) as f32 / range).clamp(0.0, 1.0);
                        let mx = lbl_r.left() + 4.0 + frac * usable_w;
                        let is_first = m_idx == 0;
                        let is_last = m_idx + 1 == model.slider_marks.len();

                        if is_last {
                            while let Some(&(prev_x, prev_w, _)) = drawn_marks.last() {
                                if prev_x + prev_w * 0.5 + 8.0 > mx - text_w * 0.5
                                    && drawn_marks.len() > 1
                                {
                                    drawn_marks.pop();
                                } else {
                                    break;
                                }
                            }
                            drawn_marks.push((mx, text_w, text));
                        } else if is_first {
                            drawn_marks.push((mx, text_w, text));
                        } else if let Some(&(prev_x, prev_w, _)) = drawn_marks.last() {
                            if mx - text_w * 0.5 >= prev_x + prev_w * 0.5 + 8.0 {
                                drawn_marks.push((mx, text_w, text));
                            }
                        }
                    }
                    for (mx, _, text) in drawn_marks {
                        ui.painter().text(
                            Pos2::new(mx, lbl_r.top() + 8.0),
                            egui::Align2::CENTER_CENTER,
                            text,
                            tick_font.clone(),
                            p.on_surface_variant,
                        );
                        ui.painter().line_segment(
                            [Pos2::new(mx, lbl_r.bottom() - 5.0), Pos2::new(mx, lbl_r.bottom())],
                            Stroke::new(1.0_f32, p.outline_variant),
                        );
                    }

                    ui.add_space(2.0);
                    let mut val_f = state.slider_val as f32;
                    let (sl_changed, sl_committed) = m3_chunky_slider(
                        ui,
                        &mut val_f,
                        min_dpi as f32,
                        max_dpi as f32,
                        50.0,
                        slider_w,
                        active_color,
                    );
                    if sl_changed {
                        let snapped = (val_f.round() as u32).clamp(min_dpi, max_dpi);
                        state.slider_val = snapped;
                        state.input_texts[sel_idx] = snapped.to_string();
                    }
                    if sl_committed {
                        apply_dpi_commit(
                            state.slider_val,
                            min_dpi,
                            max_dpi,
                            dpi_count,
                            sel_idx,
                            config,
                            state,
                        );
                        changed = true;
                    }

                    ui.add_space(4.0);
                    let (cap_r, _) =
                        ui.allocate_exact_size(Vec2::new(slider_w, 16.0), Sense::hover());
                    ui.painter().text(
                        Pos2::new(cap_r.left(), cap_r.center().y),
                        egui::Align2::LEFT_CENTER,
                        tr("slow"),
                        font_medium(12.0),
                        p.on_surface_variant,
                    );
                    ui.painter().text(
                        Pos2::new(cap_r.right(), cap_r.center().y),
                        egui::Align2::RIGHT_CENTER,
                        tr("fast"),
                        font_medium(12.0),
                        p.on_surface_variant,
                    );
                });
            });

            ui.add_space(26.0);
            ui.vertical_centered(|ui| {
                egui::Frame::none()
                    .fill(p.surface_container_low)
                    .stroke(Stroke::new(1.0_f32, p.outline_variant))
                    .rounding(Rounding::same(18.0))
                    .inner_margin(egui::Margin::symmetric(28.0, 10.0))
                    .show(ui, |ui| {
                        ui.label(display_text(
                            &format!("{} DPI", state.slider_val),
                            21.0,
                            p.primary,
                        ));
                    });
            });
            ui.add_space(10.0);
        });
    });

    changed
}

fn apply_dpi_commit(
    raw_val: u32,
    min_dpi: u32,
    max_dpi: u32,
    dpi_count: usize,
    sel_idx: usize,
    config: &mut MouseConfig,
    state: &mut DpiTabState,
) {
    let clamped = raw_val.clamp(min_dpi, max_dpi);
    let snapped = ((clamped + 25) / 50 * 50).clamp(min_dpi, max_dpi);
    let mut vals = config.dpi_values();
    let active_len = dpi_count.clamp(1, 6);
    vals[sel_idx] = snapped;
    vals[..active_len].sort();
    let new_idx = vals[..active_len]
        .iter()
        .position(|&v| v == snapped)
        .unwrap_or(sel_idx);
    config.set_dpi_values(vals);
    config.dpi_index = new_idx as u8;
    state.sync_from_config(config);
}
