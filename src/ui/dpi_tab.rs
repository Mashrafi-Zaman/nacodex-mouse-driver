use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::models::{MouseConfig, MouseModelSpec, DEFAULT_DPI_GROUPS};
use crate::strings::tr;
use crate::ui::theme::{
    body_text, child_ui, display_text, font_bold, font_medium, m3_card_frame, m3_chunky_slider,
    m3_outlined_button, medium_text, ON_SURFACE, ON_SURFACE_VARIANT, PRIMARY,
    SURFACE_CONTAINER_HIGH, SURFACE_CONTAINER_LOW,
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
                ui.label(display_text("DPI Sensitivity", 20.0, ON_SURFACE));
                ui.add_space(2.0);
                ui.label(body_text(tr("dpiTips"), 13.0, ON_SURFACE_VARIANT));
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

        ui.add_space(24.0);

        m3_card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add_space(8.0);

            // Expressive 20px-rounded stage cards
            ui.horizontal(|ui| {
                let gap = 12.0;
                let card_w = ((ui.available_width()
                    - (dpi_count.saturating_sub(1) as f32) * gap)
                    / dpi_count as f32)
                    .clamp(98.0, 134.0);
                let total_w = (dpi_count as f32) * card_w + ((dpi_count - 1) as f32) * gap;
                let side_pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                ui.add_space(side_pad);

                for i in 0..dpi_count {
                    let [r, g, b] = DEFAULT_DPI_GROUPS[i].color_rgb;
                    let color = Color32::from_rgb(r, g, b);
                    let is_sel = i == sel_idx;

                    let card_bg = if is_sel {
                        Color32::from_rgba_unmultiplied(r, g, b, 28)
                    } else {
                        SURFACE_CONTAINER_HIGH
                    };
                    let card_stroke = if is_sel {
                        Stroke::new(2.0_f32, color)
                    } else {
                        Stroke::NONE
                    };

                    let (c_rect, c_resp) =
                        ui.allocate_exact_size(Vec2::new(card_w, 102.0), Sense::click());
                    ui.painter()
                        .rect(c_rect, Rounding::same(20.0), card_bg, card_stroke);

                    ui.painter().circle_filled(
                        Pos2::new(c_rect.left() + 14.0, c_rect.top() + 22.0),
                        5.0,
                        color,
                    );
                    ui.painter().text(
                        Pos2::new(c_rect.left() + 24.0, c_rect.top() + 22.0),
                        egui::Align2::LEFT_CENTER,
                        format!("Stage {}", i + 1),
                        font_medium(12.0),
                        if is_sel { ON_SURFACE } else { ON_SURFACE_VARIANT },
                    );
                    if is_sel && card_w >= 120.0 {
                        let pill_r = Rect::from_min_size(
                            Pos2::new(c_rect.right() - 52.0, c_rect.top() + 13.0),
                            Vec2::new(42.0, 18.0),
                        );
                        ui.painter().rect_filled(
                            pill_r,
                            Rounding::same(9.0),
                            Color32::from_rgba_unmultiplied(r, g, b, 48),
                        );
                        ui.painter().text(
                            pill_r.center(),
                            egui::Align2::CENTER_CENTER,
                            "ACTIVE",
                            font_bold(9.0),
                            color,
                        );
                    }

                    let val_rect = Rect::from_min_size(
                        Pos2::new(c_rect.left() + 10.0, c_rect.top() + 48.0),
                        Vec2::new(card_w - 20.0, 36.0),
                    );
                    child_ui(ui, val_rect, |ui| {
                        if is_sel {
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut state.input_texts[i])
                                    .horizontal_align(egui::Align::Center)
                                    .frame(false)
                                    .text_color(ON_SURFACE)
                                    .font(font_bold(22.0)),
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
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.label(medium_text(
                                    &config.dpi_values()[i].to_string(),
                                    19.0,
                                    ON_SURFACE,
                                ));
                            });
                        }
                    });

                    if c_resp.hovered() {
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

            ui.add_space(46.0);

            // M3 Expressive Chunky Slider
            let active_rgb = DEFAULT_DPI_GROUPS[sel_idx].color_rgb;
            let active_color = Color32::from_rgb(active_rgb[0], active_rgb[1], active_rgb[2]);

            ui.horizontal(|ui| {
                let slider_w = (ui.available_width() - 200.0).clamp(420.0, 720.0);
                let row_w = slider_w + 100.0;
                let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                ui.add_space(side_pad);

                ui.label(medium_text(tr("slow"), 13.0, ON_SURFACE_VARIANT));
                ui.add_space(16.0);

                ui.vertical(|ui| {
                    ui.set_width(slider_w);
                    let range = (max_dpi - min_dpi) as f32;
                    let (lbl_r, _) =
                        ui.allocate_exact_size(Vec2::new(slider_w, 18.0), Sense::hover());
                    let end_x = lbl_r.right();
                    let mut last_mx = f32::NEG_INFINITY;
                    let mut drawn_marks: Vec<(f32, u32)> = Vec::new();
                    for (m_idx, &mark) in model.slider_marks.iter().enumerate() {
                        let is_first = m_idx == 0;
                        let is_last = m_idx + 1 == model.slider_marks.len();
                        let frac = ((mark.saturating_sub(min_dpi)) as f32 / range).clamp(0.0, 1.0);
                        let mx = lbl_r.left() + frac * slider_w;
                        if is_first || is_last {
                            if is_last {
                                if let Some(&(prev_x, _)) = drawn_marks.last() {
                                    if prev_x > lbl_r.left() + 1.0 && (mx - prev_x) < 54.0 {
                                        drawn_marks.pop();
                                    }
                                }
                            }
                            drawn_marks.push((mx, mark));
                            last_mx = mx;
                        } else if (mx - last_mx) >= 56.0 && (end_x - mx) >= 54.0 {
                            drawn_marks.push((mx, mark));
                            last_mx = mx;
                        }
                    }
                    for (mx, mark) in drawn_marks {
                        ui.painter().text(
                            Pos2::new(mx, lbl_r.center().y),
                            egui::Align2::CENTER_CENTER,
                            mark.to_string(),
                            font_medium(11.5),
                            ON_SURFACE_VARIANT,
                        );
                    }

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
                });

                ui.add_space(16.0);
                ui.label(medium_text(tr("fast"), 13.0, ON_SURFACE_VARIANT));
            });

            ui.add_space(22.0);
            ui.vertical_centered(|ui| {
                egui::Frame::none()
                    .fill(SURFACE_CONTAINER_LOW)
                    .rounding(Rounding::same(20.0))
                    .inner_margin(egui::Margin::symmetric(24.0, 10.0))
                    .show(ui, |ui| {
                        ui.label(display_text(
                            &format!("{} DPI", state.slider_val),
                            24.0,
                            PRIMARY,
                        ));
                    });
            });
            ui.add_space(8.0);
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
    let snapped = (clamped.div_ceil(50) * 50).min(max_dpi);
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
