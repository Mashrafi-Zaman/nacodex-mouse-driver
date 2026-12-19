use egui::{Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::assets::{mouse_image_bytes, mouse_image_natural_size};
use crate::hid_driver::DetectedDevice;
use crate::storage::ThemeMode;
use crate::strings::tr;
use crate::ui::theme::{
    body_text, child_ui, color_lerp, display_text, fit_inside, font_medium, m3_theme_selector,
    medium_text, palette, render_brand_mark,
};

pub fn render_home_screen(
    ui: &mut egui::Ui,
    devices: &[DetectedDevice],
    theme_mode: &mut ThemeMode,
) -> (Option<DetectedDevice>, bool) {
    let p = palette();
    let full_rect = ui.max_rect();
    let painter = ui.painter_at(full_rect);

    // Subtle vertical tonal gradient respecting Light/Dark palette
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(full_rect.left_top(), p.surface);
    mesh.colored_vertex(full_rect.right_top(), p.surface);
    mesh.colored_vertex(full_rect.right_bottom(), p.surface_gradient_end);
    mesh.colored_vertex(full_rect.left_bottom(), p.surface_gradient_end);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));

    let mut selected: Option<DetectedDevice> = None;
    let mut theme_changed = false;

    child_ui(ui, full_rect, |ui| {
        // Top App Bar (68px) with bottom hairline
        let header_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 68.0));
        ui.painter().line_segment(
            [
                Pos2::new(header_rect.left(), header_rect.bottom()),
                Pos2::new(header_rect.right(), header_rect.bottom()),
            ],
            Stroke::new(1.0_f32, p.outline_variant),
        );

        child_ui(ui, header_rect.shrink2(Vec2::new(32.0, 0.0)), |ui| {
            ui.horizontal_centered(|ui| {
                render_brand_mark(ui, false);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let badge_text = if devices.is_empty() {
                        "No device connected".to_string()
                    } else if devices.len() == 1 {
                        "1 device ready".to_string()
                    } else {
                        format!("{} devices ready", devices.len())
                    };
                    let dot_col = if devices.is_empty() {
                        p.on_surface_variant
                    } else {
                        p.success
                    };

                    egui::Frame::none()
                        .fill(p.surface_container)
                        .stroke(Stroke::new(1.0_f32, p.outline_variant))
                        .rounding(Rounding::same(18.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 7.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot_r, _) =
                                    ui.allocate_exact_size(Vec2::new(8.0, 14.0), Sense::hover());
                                ui.painter().circle_filled(dot_r.center(), 4.0, dot_col);
                                ui.label(medium_text(&badge_text, 12.5, p.on_surface));
                            });
                        });

                    ui.add_space(12.0);
                    if m3_theme_selector(ui, theme_mode, true) {
                        theme_changed = true;
                    }
                });
            });
        });

        // Vertically centered main hub content
        let content_h = 508.0;
        let top_pad = ((full_rect.height() - 68.0 - content_h) * 0.44).max(28.0);
        ui.add_space(top_pad);

        ui.vertical_centered(|ui| {
            ui.label(display_text("NACODEX Device Hub", 32.0, p.on_surface));
            ui.add_space(8.0);
            ui.label(body_text(
                "Customize buttons, DPI stages, macros, and wireless performance.",
                14.0,
                p.on_surface_variant,
            ));
        });

        ui.add_space(36.0);

        let avail_w = ui.available_width();
        if devices.is_empty() {
            let box_w = 460.0;
            let side_pad = ((avail_w - box_w) * 0.5).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                egui::Frame::none()
                    .fill(p.surface_container)
                    .stroke(Stroke::new(1.0_f32, p.outline_variant))
                    .rounding(Rounding::same(24.0))
                    .inner_margin(egui::Margin::symmetric(40.0, 44.0))
                    .show(ui, |ui| {
                        ui.set_width(box_w - 80.0);
                        ui.vertical_centered(|ui| {
                            let (ring_r, _) =
                                ui.allocate_exact_size(Vec2::new(40.0, 40.0), Sense::hover());
                            ui.painter().circle_filled(
                                ring_r.center(),
                                18.0,
                                p.primary_container,
                            );
                            ui.painter().circle_filled(ring_r.center(), 6.0, p.primary);
                            ui.add_space(16.0);
                            ui.label(display_text("Waiting for Mouse", 20.0, p.on_surface));
                            ui.add_space(8.0);
                            ui.label(body_text(
                                "Connect your NACODEX NJ07 / NJ08 mouse via USB cable or 2.4G wireless receiver.",
                                13.5,
                                p.on_surface_variant,
                            ));
                        });
                    });
            });
        } else {
            let gap = 24.0;
            let n = devices.len();
            let card_w = if n > 0 {
                ((avail_w - 64.0 - (n.saturating_sub(1) as f32) * gap) / (n as f32))
                    .clamp(240.0, 296.0)
            } else {
                296.0
            };
            let card_h = 408.0;
            let total_w = (n as f32) * card_w + (n.saturating_sub(1) as f32) * gap;
            let side_pad = ((avail_w - total_w) * 0.5).max(16.0);

            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                ui.add_space(side_pad);
                for (idx, dev) in devices.iter().enumerate() {
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                    let hovered = resp.hovered();
                    let hov_t = ui
                        .ctx()
                        .animate_bool_with_time(resp.id.with("card_hov"), hovered, 0.14);

                    let lift = -5.0 * hov_t;
                    let draw_rect = rect.translate(Vec2::new(0.0, lift));

                    // Subtle soft drop shadow on hover
                    if hov_t > 0.01 {
                        let sh = draw_rect.translate(Vec2::new(0.0, 8.0 * hov_t));
                        let sh_col = Color32::from_rgba_unmultiplied(
                            p.card_shadow.r(),
                            p.card_shadow.g(),
                            p.card_shadow.b(),
                            (p.card_shadow.a() as f32 * hov_t) as u8,
                        );
                        ui.painter().rect_filled(sh, Rounding::same(26.0), sh_col);
                    }

                    let fill = color_lerp(p.surface_container, p.surface_container_high, hov_t * 0.5);
                    let stroke_col = color_lerp(p.outline_variant, p.primary, hov_t);
                    let stroke_w = 1.0 + 0.8 * hov_t;
                    ui.painter().rect(
                        draw_rect,
                        Rounding::same(24.0),
                        fill,
                        Stroke::new(stroke_w, stroke_col),
                    );

                    child_ui(ui, draw_rect.shrink(20.0), |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.vertical(|ui| {
                            // Header row: Model name + mode pill
                            ui.horizontal(|ui| {
                                ui.label(display_text(dev.model.display_name, 17.5, p.on_surface));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        egui::Frame::none()
                                            .fill(p.primary_container)
                                            .rounding(Rounding::same(12.0))
                                            .inner_margin(egui::Margin::symmetric(9.0, 4.0))
                                            .show(ui, |ui| {
                                                ui.label(medium_text(
                                                    tr(dev.connect_mode.label_key()),
                                                    11.0,
                                                    p.on_primary_container,
                                                ));
                                            });
                                    },
                                );
                            });

                            ui.add_space(16.0);

                            // Mouse showcase frame (centered exact-aspect render)
                            let (stage_r, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 246.0),
                                Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                stage_r,
                                Rounding::same(18.0),
                                p.showcase_bg,
                            );
                            let (uri, bytes) = mouse_image_bytes(dev.model.display_name);
                            let (nat_w, nat_h) = mouse_image_natural_size(dev.model.display_name);
                            let img_r = fit_inside(
                                stage_r.shrink2(Vec2::new(22.0, 18.0)),
                                nat_w,
                                nat_h,
                            );
                            egui::Image::from_bytes(uri, bytes).paint_at(ui, img_r);

                            ui.add_space(18.0);

                            // Full-width pill CTA button
                            let (pill_r, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 40.0),
                                Sense::hover(),
                            );
                            let pill_fill = color_lerp(p.primary_container, p.primary, hov_t);
                            let pill_fg = color_lerp(p.on_primary_container, p.on_primary, hov_t);
                            ui.painter()
                                .rect_filled(pill_r, Rounding::same(20.0), pill_fill);
                            ui.painter().text(
                                pill_r.center(),
                                egui::Align2::CENTER_CENTER,
                                "Configure",
                                font_medium(14.0),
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
            });
        }
    });

    (selected, theme_changed)
}
