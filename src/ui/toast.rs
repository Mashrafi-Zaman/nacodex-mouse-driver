use std::time::{Duration, Instant};

use egui::{Align2, Color32, Margin, Rounding, Vec2};

use crate::ui::theme::{
    body_text, font_bold, medium_text, DANGER, ERROR_CONTAINER, ON_ERROR_CONTAINER, ON_SURFACE,
    ON_SURFACE_VARIANT, PRIMARY_CONTAINER, SUCCESS, SURFACE_CONTAINER_HIGH,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct ToastItem {
    pub title: String,
    pub description: Option<String>,
    pub kind: ToastKind,
    pub expires_at: Instant,
}

#[derive(Default)]
pub struct ToastManager {
    pub items: Vec<ToastItem>,
}

impl ToastManager {
    pub fn push(&mut self, title: impl Into<String>, description: Option<String>, kind: ToastKind) {
        self.items.push(ToastItem {
            title: title.into(),
            description,
            kind,
            expires_at: Instant::now() + Duration::from_secs(3),
        });
    }

    pub fn render(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.items.retain(|t| t.expires_at > now);
        if self.items.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));

        egui::Area::new(egui::Id::new("toast_overlay"))
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 20.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    for toast in &self.items {
                        let (fill, badge_bg, badge_fg, badge) = match toast.kind {
                            ToastKind::Success => (
                                SURFACE_CONTAINER_HIGH,
                                SUCCESS,
                                Color32::from_rgb(10, 24, 18),
                                "OK",
                            ),
                            ToastKind::Error => (
                                ERROR_CONTAINER,
                                DANGER,
                                ON_ERROR_CONTAINER,
                                "!",
                            ),
                            ToastKind::Info => (
                                SURFACE_CONTAINER_HIGH,
                                PRIMARY_CONTAINER,
                                ON_SURFACE,
                                "i",
                            ),
                        };
                        egui::Frame::none()
                            .fill(fill)
                            .rounding(Rounding::same(24.0))
                            .inner_margin(Margin::symmetric(18.0, 10.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_r, _) =
                                        ui.allocate_exact_size(Vec2::new(24.0, 24.0), egui::Sense::hover());
                                    ui.painter().circle_filled(dot_r.center(), 11.0, badge_bg);
                                    ui.painter().text(
                                        dot_r.center(),
                                        Align2::CENTER_CENTER,
                                        badge,
                                        font_bold(10.5),
                                        badge_fg,
                                    );
                                    ui.add_space(6.0);
                                    ui.vertical(|ui| {
                                        ui.label(medium_text(&toast.title, 13.5, ON_SURFACE));
                                        if let Some(desc) = &toast.description {
                                            ui.label(body_text(desc, 12.0, ON_SURFACE_VARIANT));
                                        }
                                    });
                                });
                            });
                        ui.add_space(6.0);
                    }
                });
            });
    }
}
