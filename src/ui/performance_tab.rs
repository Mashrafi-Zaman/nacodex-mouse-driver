use crate::models::{ConnectMode, MouseConfig, MouseModelSpec, LIGHT_MODES};
use crate::strings::tr;
use crate::ui::theme::{
    hand_on_hover, m3_chunky_slider, m3_section_card, m3_segmented_pill, m3_switch, medium_text,
    ON_SURFACE, ON_SURFACE_VARIANT, PRIMARY,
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

pub fn render_performance_tab(
    ui: &mut egui::Ui,
    state: &mut PerformanceTabState,
    model: &MouseModelSpec,
    connect_mode: ConnectMode,
    config: &mut MouseConfig,
) -> PerfAction {
    let mut action = PerfAction::None;

    if config.sleep_light > 0 {
        state.last_non_zero_sleep = config.sleep_light;
    }

    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            m3_section_card(ui, "Sleep Timer", tr("sleepTip"), |ui| {
                ui.horizontal(|ui| {
                    let slider_w = (ui.available_width() - 180.0).max(160.0);
                    let mut sleep_val = config.sleep_light as f32;
                    let (changed, committed) = m3_chunky_slider(
                        ui,
                        &mut sleep_val,
                        0.0,
                        100.0,
                        1.0,
                        slider_w,
                        PRIMARY,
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

                    ui.add_space(12.0);
                    let mut never = config.sleep_light == 0;
                    if m3_switch(ui, &mut never) {
                        config.sleep_light = if never {
                            0
                        } else {
                            state.last_non_zero_sleep.max(1)
                        };
                        action = PerfAction::ConfigChanged;
                    }
                    ui.label(medium_text(tr("neverSleep"), 13.0, ON_SURFACE));
                });

                ui.add_space(8.0);
                let lbl = if config.sleep_light == 0 {
                    "Sleep disabled".to_string()
                } else {
                    format!("{} {}", config.sleep_light, tr("minute"))
                };
                ui.label(medium_text(&lbl, 13.0, ON_SURFACE_VARIANT));
            });

            ui.add_space(16.0);

            m3_section_card(ui, "Scroll Direction", tr("rollerDirectionTip"), |ui| {
                ui.horizontal(|ui| {
                    for (val, key) in [(0u8, "forwardDirection"), (1u8, "reverseDirection")] {
                        if m3_segmented_pill(ui, config.scroll_flag == val, tr(key), 116.0) {
                            config.scroll_flag = val;
                            action = PerfAction::ConfigChanged;
                        }
                    }
                });
            });

            if model.has_light_setting {
                ui.add_space(16.0);
                m3_section_card(ui, "Lighting Effect", tr("lightSettingTip"), |ui| {
                    let current_label = LIGHT_MODES
                        .iter()
                        .find(|&&(v, _)| v == config.light_mode)
                        .map(|&(_, k)| tr(k))
                        .unwrap_or(tr("wave"));

                    let cb = egui::ComboBox::from_id_salt("light_mode_select")
                        .width(240.0)
                        .selected_text(medium_text(current_label, 13.5, ON_SURFACE))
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
            }
        });

        cols[1].vertical(|ui| {
            m3_section_card(ui, "Polling Rate (Hz)", tr("pollingTip"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    if connect_mode.is_wired() {
                        let _ = m3_segmented_pill(ui, true, "1000 Hz", 96.0);
                    } else {
                        for (val, label) in [
                            (0u8, "125 Hz"),
                            (1, "250 Hz"),
                            (2, "500 Hz"),
                            (3, "1000 Hz"),
                        ] {
                            if m3_segmented_pill(ui, config.report_rate == val, label, 84.0) {
                                config.report_rate = val;
                                action = PerfAction::ConfigChanged;
                            }
                        }
                    }
                });
            });

            ui.add_space(16.0);

            m3_section_card(ui, "Wake-up Method", tr("wakeUpTip"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (val, label) in [(0u8, "Button Click"), (1u8, "Move or Click")] {
                        if m3_segmented_pill(ui, config.wakeup_flag == val, label, 128.0) {
                            config.wakeup_flag = val;
                            action = PerfAction::ConfigChanged;
                        }
                    }
                });
            });
        });
    });

    action
}
