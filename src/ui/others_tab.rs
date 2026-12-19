use egui::{Rounding, Sense, Stroke, Vec2};

use crate::assets::{mouse_image_bytes, mouse_image_natural_size};
use crate::models::{ConnectMode, MouseModelSpec};
use crate::strings::tr;
use crate::ui::theme::{
    body_text, centered_modal_buttons, child_ui, display_text, fit_inside, m3_danger_button,
    m3_secondary_button, medium_text, palette,
};

#[derive(Default)]
pub struct OthersTabState {
    pub show_confirm_modal: bool,
}

pub enum OthersAction {
    None,
    RestoreFactory,
}

#[allow(clippy::too_many_arguments)]
pub fn render_others_tab(
    ui: &mut egui::Ui,
    state: &mut OthersTabState,
    model: &MouseModelSpec,
    connect_mode: ConnectMode,
    firmware_version: &str,
    battery: u8,
    charge_flag: u8,
) -> OthersAction {
    let p = palette();
    let mut action = OthersAction::None;

    let avail = ui.available_size();
    let gap = 28.0;
    let total_cap = (avail.x - gap).max(600.0);
    let showcase_w = (total_cap * 0.37).clamp(290.0, 350.0);
    let right_w = (total_cap - showcase_w).clamp(380.0, 520.0);
    let content_w = showcase_w + gap + right_w;
    let side_pad = ((avail.x - content_w) * 0.5).max(0.0);
    let card_gap = 16.0;
    let info_rows = if battery > 0 { 6 } else { 5 };
    let info_h =
        22.0 + 22.0 + 14.0 + (info_rows as f32) * 22.0 + ((info_rows - 1) as f32) * 15.0 + 22.0;
    let restore_h = 98.0;
    let content_h = info_h + card_gap + restore_h;
    let top_pad = ((avail.y - content_h) * 0.42).max(0.0);

    ui.vertical(|ui| {
        ui.add_space(top_pad);
        ui.horizontal_top(|ui| {
            ui.add_space(side_pad);

            // Large, dead-centered mouse showcase card
            let (stage_rect, stage_resp) =
                ui.allocate_exact_size(Vec2::new(showcase_w, content_h), Sense::hover());
            let hov_t = ui
                .ctx()
                .animate_bool_with_time(stage_resp.id.with("dev_img_hov"), stage_resp.hovered(), 0.16);
            ui.painter().rect(
                stage_rect,
                Rounding::same(22.0),
                p.surface_container,
                Stroke::new(1.0_f32, p.outline_variant),
            );

            let inner_stage = stage_rect.shrink2(Vec2::new(20.0, 20.0));
            let footer_h = 30.0;
            let image_area = egui::Rect::from_min_max(
                inner_stage.min,
                egui::Pos2::new(inner_stage.right(), inner_stage.bottom() - footer_h - 10.0),
            );
            ui.painter()
                .rect_filled(image_area, Rounding::same(16.0), p.showcase_bg);

            let (uri, bytes) = mouse_image_bytes(model.display_name);
            let (nat_w, nat_h) = mouse_image_natural_size(model.display_name);
            let pad_shrink = 20.0 - 4.0 * hov_t;
            let img_rect = fit_inside(
                image_area.shrink2(Vec2::new(pad_shrink, pad_shrink * 0.85)),
                nat_w,
                nat_h,
            );
            egui::Image::from_bytes(uri, bytes).paint_at(ui, img_rect);

            let footer_rect = egui::Rect::from_min_max(
                egui::Pos2::new(inner_stage.left(), inner_stage.bottom() - footer_h),
                inner_stage.max,
            );
            child_ui(ui, footer_rect, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(display_text(model.display_name, 15.5, p.on_surface));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::none()
                            .fill(p.surface_container_high)
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(9.0, 3.0))
                            .show(ui, |ui| {
                                ui.label(medium_text(
                                    &format!("PID 0x{:04X}", model.product_id),
                                    11.5,
                                    p.on_surface_variant,
                                ));
                            });
                    });
                });
            });

            ui.add_space(gap);

            // Right column with explicit non-overlapping rects aligned top & bottom
            let (col_rect, _) =
                ui.allocate_exact_size(Vec2::new(right_w, content_h), Sense::hover());
            let info_rect = egui::Rect::from_min_size(col_rect.min, Vec2::new(right_w, info_h));
            let restore_rect = egui::Rect::from_min_size(
                egui::Pos2::new(col_rect.left(), info_rect.bottom() + card_gap),
                Vec2::new(right_w, restore_h),
            );

            ui.painter().rect(
                info_rect,
                Rounding::same(20.0),
                p.surface_container,
                Stroke::new(1.0_f32, p.outline_variant),
            );
            child_ui(ui, info_rect.shrink(22.0), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(display_text("Device Information", 15.0, p.on_surface));
                    ui.add_space(14.0);
                    info_row(ui, "Model", model.display_name, true);
                    info_row(ui, "Connection", tr(connect_mode.label_key()), true);
                    info_row(ui, "Firmware", firmware_version, true);
                    info_row(ui, "Max DPI", &format!("{} DPI", model.max_dpi), true);
                    info_row(ui, "Buttons", &model.key_count.to_string(), battery > 0);
                    if battery > 0 {
                        let b_txt = if charge_flag != 0 {
                            format!("{battery}% (Charging)")
                        } else {
                            format!("{battery}%")
                        };
                        info_row(ui, "Battery", &b_txt, false);
                    }
                });
            });

            ui.painter().rect(
                restore_rect,
                Rounding::same(20.0),
                p.surface_container,
                Stroke::new(1.0_f32, p.outline_variant),
            );
            child_ui(ui, restore_rect.shrink2(Vec2::new(22.0, 18.0)), |ui| {
                ui.horizontal_centered(|ui| {
                    let text_w = (ui.available_width() - 124.0).max(160.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(text_w, ui.available_height()),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(medium_text(
                                    tr("restoreFactorySetting"),
                                    15.0,
                                    p.on_surface,
                                ));
                                ui.label(body_text(
                                    tr("restoreFactoryTip"),
                                    12.5,
                                    p.on_surface_variant,
                                ));
                            });
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(m3_danger_button(
                                tr("factoryRecovery"),
                                Vec2::new(108.0, 38.0),
                            ))
                            .clicked()
                        {
                            state.show_confirm_modal = true;
                        }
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
                    ui.label(body_text(tr("resetConfirm"), 13.5, p.on_surface));
                    ui.add_space(20.0);
                    centered_modal_buttons(ui, 218.0, |ui| {
                        if ui
                            .add(m3_secondary_button(tr("cancel"), Vec2::new(104.0, 38.0)))
                            .clicked()
                        {
                            state.show_confirm_modal = false;
                        }
                        if ui
                            .add(m3_danger_button(tr("restore"), Vec2::new(104.0, 38.0)))
                            .clicked()
                        {
                            state.show_confirm_modal = false;
                            action = OthersAction::RestoreFactory;
                        }
                    });
                });
            });
    }

    action
}

fn info_row(ui: &mut egui::Ui, label: &str, value: &str, divider: bool) {
    let p = palette();
    let (row_r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(
        row_r.left_center(),
        egui::Align2::LEFT_CENTER,
        label,
        crate::ui::theme::font_regular(13.0),
        p.on_surface_variant,
    );
    ui.painter().text(
        row_r.right_center(),
        egui::Align2::RIGHT_CENTER,
        value,
        crate::ui::theme::font_medium(13.0),
        p.on_surface,
    );
    if divider {
        ui.add_space(7.0);
        let (line_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().line_segment(
            [line_r.left_center(), line_r.right_center()],
            Stroke::new(1.0_f32, p.outline_variant),
        );
        ui.add_space(7.0);
    }
}
