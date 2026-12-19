use egui::{Color32, Rect, Rounding, Sense, Stroke, Vec2};

use crate::assets::{mouse_image_bytes, LOGO_PNG};
use crate::hid_driver::DetectedDevice;
use crate::strings::tr;
use crate::ui::theme::{
    body_text, child_ui, display_text, medium_text, ON_PRIMARY_CONTAINER, ON_SURFACE,
    ON_SURFACE_VARIANT, PRIMARY, PRIMARY_CONTAINER, SUCCESS, SURFACE, SURFACE_CONTAINER,
    SURFACE_CONTAINER_HIGH, SURFACE_CONTAINER_LOW,
};

pub fn render_home_screen(ui: &mut egui::Ui, devices: &[DetectedDevice]) -> Option<DetectedDevice> {
    let full_rect = ui.max_rect();
    let painter = ui.painter_at(full_rect);

    // M3 Expressive dark tonal surface with subtle vertical gradient
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(full_rect.left_top(), SURFACE);
    mesh.colored_vertex(full_rect.right_top(), SURFACE);
    mesh.colored_vertex(full_rect.right_bottom(), Color32::from_rgb(20, 22, 30));
    mesh.colored_vertex(full_rect.left_bottom(), Color32::from_rgb(20, 22, 30));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));

    let mut selected: Option<DetectedDevice> = None;

    child_ui(ui, full_rect, |ui| {
        // M3 Top App Bar
        let header_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 68.0));
        child_ui(ui, header_rect.shrink2(Vec2::new(32.0, 0.0)), |ui| {
            ui.horizontal_centered(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://logo.png", LOGO_PNG)
                        .max_height(32.0)
                        .maintain_aspect_ratio(true),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let badge_text = if devices.is_empty() {
                        "No device connected".to_string()
                    } else if devices.len() == 1 {
                        "1 device ready".to_string()
                    } else {
                        format!("{} devices ready", devices.len())
                    };
                    let dot_col = if devices.is_empty() {
                        ON_SURFACE_VARIANT
                    } else {
                        SUCCESS
                    };

                    egui::Frame::none()
                        .fill(SURFACE_CONTAINER)
                        .rounding(Rounding::same(20.0))
                        .inner_margin(egui::Margin::symmetric(16.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot_r, _) =
                                    ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
                                ui.painter().circle_filled(dot_r.center(), 4.0, dot_col);
                                ui.label(medium_text(&badge_text, 12.5, ON_SURFACE));
                            });
                        });
                });
            });
        });

        let content_h = 490.0;
        let top_pad = ((full_rect.height() - 68.0 - content_h) * 0.42).max(20.0);
        ui.add_space(top_pad);

        // Expressive Display Header
        ui.vertical_centered(|ui| {
            ui.label(display_text("NACODEX Device Hub", 34.0, ON_SURFACE));
            ui.add_space(8.0);
            ui.label(body_text(
                "Customize buttons, DPI stages, macros, and wireless performance.",
                14.5,
                ON_SURFACE_VARIANT,
            ));
        });

        ui.add_space(40.0);

        let avail_w = ui.available_width();
        if devices.is_empty() {
            let box_w = 440.0;
            let side_pad = ((avail_w - box_w) * 0.5).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                egui::Frame::none()
                    .fill(SURFACE_CONTAINER)
                    .rounding(Rounding::same(28.0))
                    .inner_margin(egui::Margin::symmetric(40.0, 40.0))
                    .show(ui, |ui| {
                        ui.set_width(box_w - 80.0);
                        ui.vertical_centered(|ui| {
                            ui.label(display_text("Waiting for Mouse", 20.0, ON_SURFACE));
                            ui.add_space(8.0);
                            ui.label(body_text(
                                "Connect your NACODEX NJ07 / NJ08 mouse via USB cable or 2.4G wireless receiver.",
                                13.5,
                                ON_SURFACE_VARIANT,
                            ));
                        });
                    });
            });
        } else {
            let card_w = 276.0;
            let card_h = 388.0;
            let gap = 24.0;
            let n = devices.len();
            let total_w = (n as f32) * card_w + (n.saturating_sub(1) as f32) * gap;
            let side_pad = ((avail_w - total_w) * 0.5).max(0.0);

            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                for (idx, dev) in devices.iter().enumerate() {
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                    let hovered = resp.hovered();
                    let draw_rect = if hovered {
                        rect.translate(Vec2::new(0.0, -5.0))
                    } else {
                        rect
                    };

                    let fill = if hovered {
                        SURFACE_CONTAINER_HIGH
                    } else {
                        SURFACE_CONTAINER
                    };
                    let stroke = if hovered {
                        Stroke::new(2.0_f32, PRIMARY)
                    } else {
                        Stroke::NONE
                    };

                    // M3 Expressive large 28px corner card
                    ui.painter()
                        .rect(draw_rect, Rounding::same(28.0), fill, stroke);

                    child_ui(ui, draw_rect.shrink(22.0), |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.vertical_centered(|ui| {
                            // Title + M3 tonal mode chip
                            ui.horizontal(|ui| {
                                ui.label(display_text(dev.model.display_name, 19.0, ON_SURFACE));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        egui::Frame::none()
                                            .fill(PRIMARY_CONTAINER)
                                            .rounding(Rounding::same(14.0))
                                            .inner_margin(egui::Margin::symmetric(10.0, 4.0))
                                            .show(ui, |ui| {
                                                ui.label(medium_text(
                                                    tr(dev.connect_mode.label_key()),
                                                    11.5,
                                                    ON_PRIMARY_CONTAINER,
                                                ));
                                            });
                                    },
                                );
                            });

                            ui.add_space(14.0);
                            // Tonal showcase container behind mouse image
                            let (stage_r, _) =
                                ui.allocate_exact_size(Vec2::new(196.0, 204.0), Sense::hover());
                            ui.painter().rect_filled(
                                stage_r,
                                Rounding::same(24.0),
                                SURFACE_CONTAINER_LOW,
                            );
                            let (uri, bytes) = mouse_image_bytes(dev.model.display_name);
                            child_ui(ui, stage_r, |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(12.0);
                                    ui.add(
                                        egui::Image::from_bytes(uri, bytes)
                                            .max_size(Vec2::new(144.0, 180.0))
                                            .maintain_aspect_ratio(true),
                                    );
                                });
                            });

                            ui.add_space(18.0);

                            // Full-pill M3 Expressive action button
                            let (pill_r, _) =
                                ui.allocate_exact_size(Vec2::new(172.0, 38.0), Sense::hover());
                            let pill_fill = if hovered { PRIMARY } else { PRIMARY_CONTAINER };
                            let pill_fg = if hovered {
                                Color32::WHITE
                            } else {
                                ON_PRIMARY_CONTAINER
                            };
                            ui.painter()
                                .rect_filled(pill_r, Rounding::same(19.0), pill_fill);
                            ui.painter().text(
                                pill_r.center(),
                                egui::Align2::CENTER_CENTER,
                                "Configure",
                                crate::ui::theme::font_medium(14.0),
                                pill_fg,
                            );
                        });
                    });

                    if hovered {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        selected = Some(dev.clone());
                    }
                    if idx + 1 < n {
                        ui.add_space(gap);
                    }
                }
            });
        }
    });

    selected
}
