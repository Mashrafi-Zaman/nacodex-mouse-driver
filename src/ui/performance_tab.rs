use egui::{Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::models::{ConnectMode, MouseConfig, MouseModelSpec, LIGHT_MODES};
use crate::strings::tr;
use crate::ui::theme::{
    body_text, child_ui, display_text, hand_on_hover, m3_chunky_slider, m3_segmented_pill,
    m3_switch, medium_text, palette,
};

pub struct PerformanceTabState {
    pub last_non_zero_sleep: u8,
}

impl Default for PerformanceTabState {
    fn default() -> Self {
        Self {
            last_non_zero_sleep: 10,
        }
    }
}

pub enum PerfAction {
    None,
    ConfigChanged,
    LightModeChanged(u8),
}

fn draw_perf_card(
    ui: &mut egui::Ui,
    rect: Rect,
    body: impl FnOnce(&mut egui::Ui),
) {
    let p = palette();
    ui.painter().rect(
        rect,
        Rounding::same(20.0),
        p.surface_container,
        Stroke::new(1.0_f32, p.outline_variant),
    );
    child_ui(ui, rect.shrink2(Vec2::new(22.0, 20.0)), |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            body(ui);
        });
    });
}

fn card_header(ui: &mut egui::Ui, title: &str, description: &str) {
    let p = palette();
    ui.label(medium_text(title, 15.0, p.on_surface));
    ui.add_space(4.0);
    ui.label(body_text(description, 12.5, p.on_surface_variant));
}

pub fn render_performance_tab(
    ui: &mut egui::Ui,
    state: &mut PerformanceTabState,
    model: &MouseModelSpec,
    connect_mode: ConnectMode,
    config: &mut MouseConfig,
) -> PerfAction {
    let p = palette();
    let mut action = PerfAction::None;

    if config.sleep_light > 0 {
        state.last_non_zero_sleep = config.sleep_light;
    }

    let avail_w = ui.available_width();
    let col_gap = 16.0;
    let row_gap = 16.0;
    let col_w = ((avail_w - col_gap) * 0.5).max(320.0);
    let total_w = col_w * 2.0 + col_gap;

    let row1_h = 160.0;
    let row2_h = 138.0;
    let row3_h = if model.has_light_setting { 134.0 } else { 104.0 };
    let grid_h = row1_h + row_gap + row2_h + row_gap + row3_h;

    ui.vertical(|ui| {
        ui.label(display_text("Performance", 20.0, p.on_surface));
        ui.add_space(2.0);
        ui.label(body_text(
            "Tune polling rate, sleep timer, scrolling, and wake-up behavior.",
            13.0,
            p.on_surface_variant,
        ));
        ui.add_space(20.0);

        let (grid_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, grid_h), Sense::hover());

        // Row 1: Sleep Timer | Polling Rate (equal height)
        let r1_left = Rect::from_min_size(grid_rect.min, Vec2::new(col_w, row1_h));
        let r1_right = Rect::from_min_size(
            Pos2::new(grid_rect.left() + col_w + col_gap, grid_rect.top()),
            Vec2::new(col_w, row1_h),
        );

        draw_perf_card(ui, r1_left, |ui| {
            let header_h = 30.0;
            let ctrl_h = 36.0;
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), header_h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(medium_text("Sleep Timer", 15.0, p.on_surface));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let mut never = config.sleep_light == 0;
                        if m3_switch(ui, &mut never) {
                            config.sleep_light = if never {
                                0
                            } else {
                                state.last_non_zero_sleep.max(1)
                            };
                            action = PerfAction::ConfigChanged;
                        }
                        ui.label(medium_text(tr("neverSleep"), 12.5, p.on_surface_variant));
                    });
                },
            );
            ui.add_space(6.0);
            ui.label(body_text(tr("sleepTip"), 12.5, p.on_surface_variant));

            // Push bottom control row flush to symmetric bottom padding
            let bottom_y = r1_left.bottom() - 20.0 - ctrl_h;
            let spacer = (bottom_y - ui.cursor().top()).max(12.0);
            ui.add_space(spacer);

            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), ctrl_h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let badge_w = 72.0;
                    let slider_w = (ui.available_width() - badge_w - 14.0).max(140.0);
                    let mut sleep_val = config.sleep_light as f32;
                    let (changed, committed) = m3_chunky_slider(
                        ui,
                        &mut sleep_val,
                        0.0,
                        100.0,
                        1.0,
                        slider_w,
                        p.primary,
                    );
                    if changed {
                        config.sleep_light = sleep_val.round() as u8;
                        if config.sleep_light > 0 {
                            state.last_non_zero_sleep = config.sleep_light;
                        }
                    }
                    if committed {
                        action = PerfAction::ConfigChanged;
                    }

                    ui.add_space(14.0);
                    let lbl = if config.sleep_light == 0 {
                        "Off".to_string()
                    } else {
                        format!("{} min", config.sleep_light)
                    };
                    let (b_rect, _) =
                        ui.allocate_exact_size(Vec2::new(badge_w, 32.0), Sense::hover());
                    ui.painter().rect(
                        b_rect,
                        Rounding::same(16.0),
                        p.surface_container_high,
                        Stroke::new(1.0_f32, p.outline_variant),
                    );
                    ui.painter().text(
                        b_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        lbl,
                        crate::ui::theme::font_medium(12.5),
                        p.on_surface,
                    );
                },
            );
        });

        draw_perf_card(ui, r1_right, |ui| {
            let header_h = 30.0;
            let ctrl_h = 36.0;
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), header_h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(medium_text("Polling Rate (Hz)", 15.0, p.on_surface));
                },
            );
            ui.add_space(6.0);
            ui.label(body_text(tr("pollingTip"), 12.5, p.on_surface_variant));

            let bottom_y = r1_right.bottom() - 20.0 - ctrl_h;
            let spacer = (bottom_y - ui.cursor().top()).max(12.0);
            ui.add_space(spacer);

            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), ctrl_h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if connect_mode.is_wired() {
                        let _ = m3_segmented_pill(ui, true, "1000 Hz", 104.0);
                        ui.add_space(6.0);
                        ui.label(medium_text(
                            "Fixed in Wired mode",
                            12.5,
                            p.on_surface_variant,
                        ));
                    } else {
                        let seg_w = ((ui.available_width() - 24.0) * 0.25).max(70.0);
                        for (val, label) in [
                            (0u8, "125 Hz"),
                            (1, "250 Hz"),
                            (2, "500 Hz"),
                            (3, "1000 Hz"),
                        ] {
                            if m3_segmented_pill(ui, config.report_rate == val, label, seg_w) {
                                config.report_rate = val;
                                action = PerfAction::ConfigChanged;
                            }
                        }
                    }
                },
            );
        });

        // Row 2: Scroll Direction | Wake-up Method (equal height)
        let r2_y = r1_left.bottom() + row_gap;
        let r2_left = Rect::from_min_size(Pos2::new(grid_rect.left(), r2_y), Vec2::new(col_w, row2_h));
        let r2_right = Rect::from_min_size(
            Pos2::new(grid_rect.left() + col_w + col_gap, r2_y),
            Vec2::new(col_w, row2_h),
        );

        draw_perf_card(ui, r2_left, |ui| {
            card_header(ui, "Scroll Direction", tr("rollerDirectionTip"));
            ui.add_space(18.0);
            let seg_w = ((ui.available_width() - 8.0) * 0.5).max(110.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (val, key) in [(0u8, "forwardDirection"), (1u8, "reverseDirection")] {
                    if m3_segmented_pill(ui, config.scroll_flag == val, tr(key), seg_w) {
                        config.scroll_flag = val;
                        action = PerfAction::ConfigChanged;
                    }
                }
            });
        });

        draw_perf_card(ui, r2_right, |ui| {
            card_header(ui, "Wake-up Method", tr("wakeUpTip"));
            ui.add_space(18.0);
            let seg_w = ((ui.available_width() - 8.0) * 0.5).max(110.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (val, label) in [(0u8, "Button Click"), (1u8, "Move or Click")] {
                    if m3_segmented_pill(ui, config.wakeup_flag == val, label, seg_w) {
                        config.wakeup_flag = val;
                        action = PerfAction::ConfigChanged;
                    }
                }
            });
        });

        // Row 3: Lighting Effect + Summary (NJ08) OR full-width Hardware Summary (NJ07)
        let r3_y = r2_left.bottom() + row_gap;
        let rate_hz = if connect_mode.is_wired() {
            "1000 Hz"
        } else {
            match config.report_rate {
                0 => "125 Hz",
                1 => "250 Hz",
                2 => "500 Hz",
                _ => "1000 Hz",
            }
        };
        let sleep_txt = if config.sleep_light == 0 {
            "Never".to_string()
        } else {
            format!("{} min", config.sleep_light)
        };
        let wake_txt = if config.wakeup_flag == 0 {
            "Button Click"
        } else {
            "Move or Click"
        };
        let scroll_txt = if config.scroll_flag == 0 {
            tr("forwardDirection")
        } else {
            tr("reverseDirection")
        };

        if model.has_light_setting {
            let r3_left =
                Rect::from_min_size(Pos2::new(grid_rect.left(), r3_y), Vec2::new(col_w, row3_h));
            let r3_right = Rect::from_min_size(
                Pos2::new(grid_rect.left() + col_w + col_gap, r3_y),
                Vec2::new(col_w, row3_h),
            );

            draw_perf_card(ui, r3_left, |ui| {
                card_header(ui, "Lighting Effect", tr("lightSettingTip"));
                ui.add_space(16.0);
                let current_label = LIGHT_MODES
                    .iter()
                    .find(|&&(v, _)| v == config.light_mode)
                    .map(|&(_, k)| tr(k))
                    .unwrap_or(tr("wave"));

                let cb = egui::ComboBox::from_id_salt("light_mode_select")
                    .width(ui.available_width().min(320.0))
                    .selected_text(medium_text(current_label, 13.0, p.on_surface))
                    .show_ui(ui, |ui| {
                        for &(val, key) in LIGHT_MODES {
                            let opt = ui.selectable_label(config.light_mode == val, tr(key));
                            hand_on_hover(&opt);
                            if opt.clicked() {
                                config.light_mode = val;
                                action = PerfAction::LightModeChanged(val);
                            }
                        }
                    });
                hand_on_hover(&cb.response);
            });

            draw_perf_card(ui, r3_right, |ui| {
                card_header(
                    ui,
                    "Onboard Memory Summary",
                    "Saved directly to the mouse and retained after closing.",
                );
                ui.add_space(12.0);
                render_summary_tiles(ui, rate_hz, &sleep_txt, wake_txt, scroll_txt, true);
            });
        } else {
            let r3_full =
                Rect::from_min_size(Pos2::new(grid_rect.left(), r3_y), Vec2::new(total_w, row3_h));
            ui.painter().rect(
                r3_full,
                Rounding::same(20.0),
                p.surface_container,
                Stroke::new(1.0_f32, p.outline_variant),
            );
            let inner = r3_full.shrink2(Vec2::new(22.0, 18.0));
            let cy = inner.center().y;

            // Left: green status dot + heading + subtitle (vertically centered)
            let dot_c = Pos2::new(inner.left() + 5.0, cy - 10.0);
            ui.painter().circle_filled(dot_c, 4.0, p.success);
            ui.painter().text(
                Pos2::new(inner.left() + 17.0, cy - 10.0),
                egui::Align2::LEFT_CENTER,
                "Onboard Memory Summary",
                crate::ui::theme::font_bold(15.0),
                p.on_surface,
            );
            ui.painter().text(
                Pos2::new(inner.left() + 17.0, cy + 11.0),
                egui::Align2::LEFT_CENTER,
                "Saved directly to onboard mouse memory.",
                crate::ui::theme::font_regular(12.5),
                p.on_surface_variant,
            );

            // Right: 4 clean equal-height stat tiles (strict left-to-right, no colons)
            let stats = [
                ("POLLING", rate_hz),
                ("SLEEP", sleep_txt.as_str()),
                ("WAKE", wake_txt),
                ("SCROLL", scroll_txt),
            ];
            let tile_gap = 10.0;
            let tile_h = 56.0;
            let lbl_font = crate::ui::theme::font_medium(11.0);
            let val_font = crate::ui::theme::font_bold(13.5);
            let widths: Vec<f32> = stats
                .iter()
                .map(|(k, v)| {
                    let kw = ui
                        .painter()
                        .layout_no_wrap((*k).to_string(), lbl_font.clone(), p.on_surface_variant)
                        .size()
                        .x;
                    let vw = ui
                        .painter()
                        .layout_no_wrap((*v).to_string(), val_font.clone(), p.on_surface)
                        .size()
                        .x;
                    kw.max(vw).max(68.0) + 32.0
                })
                .collect();
            let total_tiles_w: f32 =
                widths.iter().sum::<f32>() + tile_gap * (stats.len() as f32 - 1.0);
            let mut tx = inner.right() - total_tiles_w;
            let ty = cy - tile_h * 0.5;
            for ((k, v), tw) in stats.iter().zip(widths.iter()) {
                let tr_rect = Rect::from_min_size(Pos2::new(tx, ty), Vec2::new(*tw, tile_h));
                paint_summary_tile(ui, tr_rect, k, v);
                tx += *tw + tile_gap;
            }
        }
    });

    action
}

fn render_summary_tiles(
    ui: &mut egui::Ui,
    rate_hz: &str,
    sleep_txt: &str,
    wake_txt: &str,
    scroll_txt: &str,
    fill_width: bool,
) {
    let stats = [
        ("POLLING", rate_hz),
        ("SLEEP", sleep_txt),
        ("WAKE", wake_txt),
        ("SCROLL", scroll_txt),
    ];
    let gap = 8.0;
    let tile_h = 52.0;
    let avail_w = ui.available_width();
    let (row_r, _) = ui.allocate_exact_size(Vec2::new(avail_w, tile_h), Sense::hover());
    let tw = if fill_width {
        ((avail_w - gap * (stats.len() as f32 - 1.0)) / stats.len() as f32).max(70.0)
    } else {
        112.0
    };
    for (i, (k, v)) in stats.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(row_r.left() + (i as f32) * (tw + gap), row_r.top()),
            Vec2::new(tw, tile_h),
        );
        paint_summary_tile(ui, rect, k, v);
    }
}

fn paint_summary_tile(ui: &mut egui::Ui, rect: Rect, label: &str, value: &str) {
    let p = palette();
    ui.painter().rect(
        rect,
        Rounding::same(14.0),
        p.surface_container_low,
        Stroke::new(1.0_f32, p.outline_variant),
    );
    ui.painter().text(
        Pos2::new(rect.left() + 14.0, rect.center().y - 9.0),
        egui::Align2::LEFT_CENTER,
        label,
        crate::ui::theme::font_medium(11.0),
        p.on_surface_variant,
    );
    let val_clip = rect.shrink2(Vec2::new(12.0, 0.0));
    ui.painter().with_clip_rect(val_clip).text(
        Pos2::new(rect.left() + 14.0, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        value,
        crate::ui::theme::font_bold(13.5),
        p.on_surface,
    );
}
