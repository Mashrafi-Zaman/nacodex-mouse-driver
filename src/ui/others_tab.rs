use egui::Vec2;

use crate::assets::mouse_image_bytes;
use crate::models::{ConnectMode, MouseModelSpec};
use crate::strings::tr;
use crate::ui::theme::{
    body_text, display_text, m3_card_frame, m3_danger_button, m3_secondary_button, medium_text,
    ON_SURFACE, ON_SURFACE_VARIANT,
};

#[derive(Default)]
pub struct OthersTabState {
    pub show_confirm_modal: bool,
}

/// Returns `true` if user confirmed restoring factory settings.
pub fn render_others_tab(
    ui: &mut egui::Ui,
    state: &mut OthersTabState,
    model: &MouseModelSpec,
    connect_mode: ConnectMode,
    firmware_version: &str,
) -> bool {
    let mut do_restore = false;

    let avail = ui.available_size();
    let content_w = 220.0 + 48.0 + 480.0;
    let side_pad = ((avail.x - content_w) * 0.5).max(0.0);
    let top_pad = ((avail.y - 400.0) * 0.45).max(0.0);

    ui.vertical(|ui| {
        ui.add_space(top_pad);
        ui.horizontal(|ui| {
            ui.add_space(side_pad);
            let (uri, bytes) = mouse_image_bytes(model.display_name);
            ui.add(
                egui::Image::from_bytes(uri, bytes)
                    .max_size(Vec2::new(220.0, 400.0))
                    .maintain_aspect_ratio(true),
            );

            ui.add_space(48.0);

            ui.vertical(|ui| {
                ui.set_width(480.0);
                ui.add_space(36.0);

                m3_card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(display_text("Device Information", 17.0, ON_SURFACE));
                    ui.add_space(14.0);
                    info_row(ui, "Model", model.display_name);
                    info_row(ui, "Connection", tr(connect_mode.label_key()));
                    info_row(ui, "Firmware", firmware_version);
                    info_row(ui, "Max DPI", &format!("{} DPI", model.max_dpi));
                });

                ui.add_space(16.0);

                m3_card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(300.0);
                            ui.label(medium_text(tr("restoreFactorySetting"), 15.5, ON_SURFACE));
                            ui.add_space(4.0);
                            ui.label(body_text(
                                tr("restoreFactoryTip"),
                                12.5,
                                ON_SURFACE_VARIANT,
                            ));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(m3_danger_button(tr("factoryRecovery"), Vec2::new(104.0, 40.0)))
                                .clicked()
                            {
                                state.show_confirm_modal = true;
                            }
                        });
                    });
                });
            });
        });
    });

    if state.show_confirm_modal {
        egui::Window::new(tr("restoreFactorySetting"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(420.0, 160.0))
            .show(ui.ctx(), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(body_text(tr("resetConfirm"), 14.0, ON_SURFACE));
                    ui.add_space(22.0);
                    let row_w = 218.0;
                    let side_pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        if ui
                            .add(m3_secondary_button(tr("cancel"), Vec2::new(104.0, 38.0)))
                            .clicked()
                        {
                            state.show_confirm_modal = false;
                        }
                        ui.add_space(10.0);
                        if ui
                            .add(m3_danger_button(tr("restore"), Vec2::new(104.0, 38.0)))
                            .clicked()
                        {
                            state.show_confirm_modal = false;
                            do_restore = true;
                        }
                    });
                });
            });
    }

    do_restore
}

fn info_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(body_text(label, 13.5, ON_SURFACE_VARIANT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(medium_text(value, 13.5, ON_SURFACE));
        });
    });
    ui.add_space(6.0);
}
