use eframe::egui;
use egui::*;
use std::f32::consts::{PI, TAU};

/// AC3-style radar HUD -- top-right circle tracking mouse position.
///
/// Two FCS modes:
///   ABSOLUTE (default): radar center = screen center. 1:1 mapping.
///   RELATIVE FCS:       radar center = radar's own center. Nonlinear
///                        log-polar mapping -- center magnified, edges compressed.
///
/// Debug panel: toggle to see the warp function plotted as a graph, plus
/// a curvilinear grid showing how a uniform cartesian grid in screen space
/// deforms under the radial warp inside the radar circle.

struct RadarApp {
    sweep_angle: f32,
    relative_fcs: bool,
    debug_mode: bool,
    /// Curvature parameter. k=0 is linear, higher = more fisheye.
    k: f32,
}

impl Default for RadarApp {
    fn default() -> Self {
        Self {
            sweep_angle: 0.0,
            relative_fcs: false,
            debug_mode: false,
            k: 5.0,
        }
    }
}

const RADIUS: f32 = 100.0;
const MARGIN: f32 = 10.0;

// ============================================================================
// The warp function, isolated as pure math for study.
//
//   warp(r, k) : [0,1] -> [0,1]
//
//   r = normalized input radius (linear screen distance / max_extent)
//   k = curvature parameter
//
//   Returns normalized output radius (radar distance / RADIUS)
//
//   k=0: identity (linear)
//   k>0: log curve, center magnification
//         f(r) = ln(1 + k*r) / ln(1 + k)
//
//   Properties:
//     f(0) = 0
//     f(1) = 1
//     f'(0) = k / ln(1+k)          -- slope at origin (magnification factor)
//     f'(1) = k / ((1+k) * ln(1+k)) -- slope at edge (compression factor)
//     f'(0) / f'(1) = 1 + k        -- magnification ratio center vs edge
//
//   Inverse (for the debug grid -- maps radar coord back to screen coord):
//     f_inv(s) = ((1+k)^s - 1) / k
//
// ============================================================================

/// Forward warp: screen-normalized radius -> radar-normalized radius
fn warp(r: f32, k: f32) -> f32 {
    if k < 0.001 {
        r // degenerate to linear
    } else {
        (1.0 + k * r).ln() / (1.0 + k).ln()
    }
}

/// Inverse warp: radar-normalized radius -> screen-normalized radius
fn warp_inv(s: f32, k: f32) -> f32 {
    if k < 0.001 {
        s
    } else {
        ((1.0 + k).powf(s) - 1.0) / k
    }
}

/// Derivative of warp at r: instantaneous magnification
fn warp_deriv(r: f32, k: f32) -> f32 {
    if k < 0.001 {
        1.0
    } else {
        k / ((1.0 + k * r) * (1.0 + k).ln())
    }
}

impl eframe::App for RadarApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        let dt = ctx.input(|i| i.stable_dt);
        self.sweep_angle = (self.sweep_angle + dt * 1.5) % TAU;

        let screen = ctx.screen_rect();
        let radar_center = Pos2::new(
            screen.max.x - MARGIN - RADIUS,
            screen.min.y + MARGIN + RADIUS,
        );

        // Left panel: debug controls + visualizations
        if self.debug_mode {
            egui::SidePanel::left("debug_panel")
                .default_width(320.0)
                .show(ctx, |ui| {
                    self.debug_ui(ui);
                });
        }

        // Dark background
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_gray(12)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("move mouse around the window")
                            .color(Color32::from_gray(60))
                            .size(12.0),
                    );
                    ui.separator();
                    if ui.selectable_label(self.debug_mode, RichText::new("DEBUG").monospace().size(11.0)).clicked() {
                        self.debug_mode = !self.debug_mode;
                    }
                });
            });

        // Paint radar on foreground layer
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("radar")));

        self.paint_radar_chrome(&painter, radar_center);
        if self.debug_mode {
            self.paint_curvilinear_grid(&painter, radar_center);
        }
        self.paint_sweep(&painter, radar_center);
        self.paint_mouse_vector(&painter, ctx, radar_center, screen);
        self.paint_range_rings_labels(&painter, radar_center);
        self.paint_fcs_button(&painter, ctx, radar_center);
    }
}

impl RadarApp {
    fn warp_radius(&self, r_norm: f32) -> f32 {
        if self.relative_fcs {
            RADIUS * warp(r_norm, self.k)
        } else {
            RADIUS * r_norm
        }
    }

    // ========================================================================
    // Debug panel: function plot + derivative + curvilinear grid explanation
    // ========================================================================

    fn debug_ui(&mut self, ui: &mut Ui) {
        ui.heading(RichText::new("WARP FUNCTION DEBUG").monospace().size(13.0));
        ui.separator();

        // k slider
        ui.horizontal(|ui| {
            ui.label(RichText::new("k =").monospace());
            ui.add(Slider::new(&mut self.k, 0.0..=20.0).step_by(0.1));
        });

        // Stats
        let mag_origin = warp_deriv(0.0, self.k);
        let mag_edge = warp_deriv(1.0, self.k);
        ui.label(RichText::new(format!(
            "f'(0) = {:.2}x  f'(1) = {:.2}x  ratio = {:.1}x",
            mag_origin, mag_edge, mag_origin / mag_edge.max(0.001)
        )).monospace().size(11.0).color(Color32::from_rgb(0, 200, 0)));

        ui.add_space(8.0);
        ui.label(RichText::new("f(r) = ln(1 + k*r) / ln(1 + k)").monospace().size(10.0).color(Color32::from_gray(120)));
        ui.label(RichText::new("f_inv(s) = ((1+k)^s - 1) / k").monospace().size(10.0).color(Color32::from_gray(120)));

        ui.add_space(8.0);

        // Plot: warp function f(r) and derivative f'(r)
        self.paint_warp_plot(ui);

        ui.add_space(12.0);

        // Plot: inverse function f_inv(s)
        self.paint_inverse_plot(ui);

        ui.add_space(12.0);

        // Legend for curvilinear grid
        ui.label(RichText::new("CURVILINEAR GRID (in radar)").monospace().size(11.0));
        ui.label(RichText::new(
            "Cyan lines = uniform screen-space grid\n\
             warped through f(r) into radar coords.\n\
             Spacing compression = visual density."
        ).size(11.0).color(Color32::from_gray(100)));
    }

    /// Plot f(r) warp curve and f'(r) derivative on a unit square
    fn paint_warp_plot(&self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(300.0, 180.0), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 2.0, Color32::from_gray(20));

        let plot = rect.shrink(20.0);

        // Axes
        let axis_color = Color32::from_gray(50);
        painter.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0, axis_color));
        painter.line_segment([plot.left_bottom(), plot.left_top()], Stroke::new(1.0, axis_color));

        // Diagonal reference (identity / linear)
        painter.line_segment(
            [plot.left_bottom(), plot.right_top()],
            Stroke::new(0.5, Color32::from_gray(35)),
        );

        // Axis labels
        let tiny = FontId::monospace(9.0);
        let dim = Color32::from_gray(80);
        painter.text(plot.left_bottom() + Vec2::new(-2.0, 10.0), Align2::LEFT_TOP, "0", tiny.clone(), dim);
        painter.text(plot.right_bottom() + Vec2::new(0.0, 10.0), Align2::CENTER_TOP, "1", tiny.clone(), dim);
        painter.text(plot.left_top() + Vec2::new(-14.0, 0.0), Align2::RIGHT_CENTER, "1", tiny.clone(), dim);
        painter.text(plot.left_bottom() + Vec2::new(plot.width() * 0.5, 16.0), Align2::CENTER_TOP, "r (screen)", tiny.clone(), dim);

        // Title
        painter.text(
            Pos2::new(plot.center().x, rect.min.y + 6.0),
            Align2::CENTER_TOP,
            "f(r) warp + f'(r) derivative",
            FontId::monospace(10.0),
            Color32::from_gray(140),
        );

        // Plot warp function: green
        let n = 200;
        let warp_points: Vec<Pos2> = (0..=n).map(|i| {
            let r = i as f32 / n as f32;
            let f = warp(r, self.k);
            Pos2::new(
                plot.min.x + r * plot.width(),
                plot.max.y - f * plot.height(),
            )
        }).collect();
        paint_polyline(&painter, &warp_points, Color32::from_rgb(0, 220, 0), 2.0);

        // Plot derivative: orange, scaled so max visible value fits
        let max_deriv = warp_deriv(0.0, self.k).max(1.0);
        let deriv_points: Vec<Pos2> = (0..=n).map(|i| {
            let r = i as f32 / n as f32;
            let d = warp_deriv(r, self.k) / max_deriv; // normalized to [0,1]
            Pos2::new(
                plot.min.x + r * plot.width(),
                plot.max.y - d * plot.height(),
            )
        }).collect();
        paint_polyline(&painter, &deriv_points, Color32::from_rgb(255, 140, 40), 1.0);

        // Legend
        let leg_y = rect.min.y + 18.0;
        painter.line_segment(
            [Pos2::new(plot.min.x + 4.0, leg_y), Pos2::new(plot.min.x + 20.0, leg_y)],
            Stroke::new(2.0, Color32::from_rgb(0, 220, 0)),
        );
        painter.text(Pos2::new(plot.min.x + 24.0, leg_y), Align2::LEFT_CENTER, "f(r)", FontId::monospace(9.0), Color32::from_rgb(0, 220, 0));

        painter.line_segment(
            [Pos2::new(plot.min.x + 60.0, leg_y), Pos2::new(plot.min.x + 76.0, leg_y)],
            Stroke::new(1.0, Color32::from_rgb(255, 140, 40)),
        );
        painter.text(
            Pos2::new(plot.min.x + 80.0, leg_y), Align2::LEFT_CENTER,
            format!("f'(r) / {:.1}", max_deriv),
            FontId::monospace(9.0), Color32::from_rgb(255, 140, 40),
        );
    }

    /// Plot inverse function f_inv(s)
    fn paint_inverse_plot(&self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(300.0, 140.0), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 2.0, Color32::from_gray(20));

        let plot = rect.shrink(20.0);

        let axis_color = Color32::from_gray(50);
        painter.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0, axis_color));
        painter.line_segment([plot.left_bottom(), plot.left_top()], Stroke::new(1.0, axis_color));
        painter.line_segment(
            [plot.left_bottom(), plot.right_top()],
            Stroke::new(0.5, Color32::from_gray(35)),
        );

        let tiny = FontId::monospace(9.0);
        let dim = Color32::from_gray(80);
        painter.text(plot.left_bottom() + Vec2::new(plot.width() * 0.5, 16.0), Align2::CENTER_TOP, "s (radar)", tiny.clone(), dim);

        painter.text(
            Pos2::new(plot.center().x, rect.min.y + 6.0),
            Align2::CENTER_TOP,
            "f_inv(s) -- radar back to screen",
            FontId::monospace(10.0),
            Color32::from_gray(140),
        );

        let n = 200;
        let inv_points: Vec<Pos2> = (0..=n).map(|i| {
            let s = i as f32 / n as f32;
            let r = warp_inv(s, self.k).min(1.0);
            Pos2::new(
                plot.min.x + s * plot.width(),
                plot.max.y - r * plot.height(),
            )
        }).collect();
        paint_polyline(&painter, &inv_points, Color32::from_rgb(100, 180, 255), 2.0);

        painter.text(
            Pos2::new(plot.min.x + 4.0, rect.min.y + 18.0),
            Align2::LEFT_CENTER,
            "f_inv(s)",
            FontId::monospace(9.0),
            Color32::from_rgb(100, 180, 255),
        );
    }

    // ========================================================================
    // Curvilinear grid: uniform screen-space lat/lon grid warped into radar
    // ========================================================================

    fn paint_curvilinear_grid(&self, painter: &Painter, center: Pos2) {
        if !self.relative_fcs {
            return; // linear mode = uniform grid = nothing interesting to show
        }

        let grid_color = Color32::from_rgba_unmultiplied(0, 180, 220, 50);
        let n_radial = 12;  // concentric lines (constant r in screen space)
        let n_angular = 16; // radial lines (constant theta)
        let samples = 64;   // points per curve

        // Radial lines: evenly spaced screen-r, warped into radar-r
        // These are the "latitude" lines -- circles in screen space that
        // become unevenly spaced circles in radar space
        for i in 1..=n_radial {
            let r_screen = i as f32 / n_radial as f32; // uniform in screen
            let r_radar = RADIUS * warp(r_screen, self.k);
            if r_radar > RADIUS { continue; }
            painter.circle_stroke(
                center,
                r_radar,
                Stroke::new(0.4, grid_color),
            );
        }

        // Angular lines: evenly spaced theta, drawn as radial spokes.
        // These pass through unchanged (warp is radial-only), so they're
        // straight lines from center to edge. But we draw them segmented
        // to show the radial compression via dot density.
        for i in 0..n_angular {
            let theta = i as f32 / n_angular as f32 * TAU;
            let dx = theta.cos();
            let dy = theta.sin();

            // Draw as dashed segments showing the compression
            let points: Vec<Pos2> = (0..=samples).map(|j| {
                let r_screen = j as f32 / samples as f32;
                let r_radar = RADIUS * warp(r_screen, self.k);
                center + Vec2::new(dx * r_radar, dy * r_radar)
            }).collect();
            paint_polyline(painter, &points, grid_color, 0.4);
        }

        // Warped cartesian grid lines: horizontal and vertical lines in
        // screen space, transformed point-by-point through polar decompose
        // -> warp -> polar recompose. These are the interesting curvilinear
        // shapes that show the actual spatial distortion.
        let grid_lines = 8; // lines in each direction
        let cart_color = Color32::from_rgba_unmultiplied(220, 180, 0, 45);

        for i in 0..=grid_lines {
            let t = (i as f32 / grid_lines as f32) * 2.0 - 1.0; // -1..1

            // Horizontal line: y = t, x sweeps -1..1
            let h_points: Vec<Pos2> = (0..=samples).filter_map(|j| {
                let x = (j as f32 / samples as f32) * 2.0 - 1.0;
                let y = t;
                self.warp_cartesian_point(x, y, center)
            }).collect();
            if h_points.len() > 1 {
                paint_polyline(painter, &h_points, cart_color, 0.6);
            }

            // Vertical line: x = t, y sweeps -1..1
            let v_points: Vec<Pos2> = (0..=samples).filter_map(|j| {
                let y = (j as f32 / samples as f32) * 2.0 - 1.0;
                let x = t;
                self.warp_cartesian_point(x, y, center)
            }).collect();
            if v_points.len() > 1 {
                paint_polyline(painter, &v_points, cart_color, 0.6);
            }
        }
    }

    /// Take a point in normalized screen space [-1,1]x[-1,1], decompose to
    /// polar, warp the radius, recompose, and return radar-space pixel coords.
    /// Returns None if the point maps outside the radar circle.
    fn warp_cartesian_point(&self, x: f32, y: f32, center: Pos2) -> Option<Pos2> {
        let r = (x * x + y * y).sqrt();
        if r > 1.0 { return None; }
        if r < 0.001 { return Some(center); }

        let theta = y.atan2(x);
        let r_warped = RADIUS * warp(r, self.k);

        Some(center + Vec2::new(theta.cos() * r_warped, theta.sin() * r_warped))
    }

    // ========================================================================
    // Radar rendering
    // ========================================================================

    fn paint_radar_chrome(&self, painter: &Painter, center: Pos2) {
        painter.circle_filled(center, RADIUS, Color32::from_rgba_unmultiplied(0, 8, 0, 220));

        for frac in [0.25, 0.5, 0.75, 1.0] {
            let r = self.warp_radius(frac);
            painter.circle_stroke(
                center,
                r,
                Stroke::new(
                    if frac == 1.0 { 1.5 } else { 0.5 },
                    Color32::from_rgba_unmultiplied(0, 80, 0, 120),
                ),
            );
        }

        let dim = Color32::from_rgba_unmultiplied(0, 60, 0, 100);
        painter.line_segment(
            [center - Vec2::new(RADIUS, 0.0), center + Vec2::new(RADIUS, 0.0)],
            Stroke::new(0.5, dim),
        );
        painter.line_segment(
            [center - Vec2::new(0.0, RADIUS), center + Vec2::new(0.0, RADIUS)],
            Stroke::new(0.5, dim),
        );

        let diag = RADIUS * 0.707;
        painter.line_segment(
            [center - Vec2::new(diag, diag), center + Vec2::new(diag, diag)],
            Stroke::new(0.3, Color32::from_rgba_unmultiplied(0, 40, 0, 80)),
        );
        painter.line_segment(
            [center + Vec2::new(-diag, diag), center + Vec2::new(diag, -diag)],
            Stroke::new(0.3, Color32::from_rgba_unmultiplied(0, 40, 0, 80)),
        );
    }

    fn paint_sweep(&self, painter: &Painter, center: Pos2) {
        let sweep_end = center + Vec2::new(
            self.sweep_angle.cos() * RADIUS,
            self.sweep_angle.sin() * RADIUS,
        );
        painter.line_segment(
            [center, sweep_end],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 200, 0, 100)),
        );

        for i in 1..8 {
            let trail_angle = self.sweep_angle - (i as f32) * 0.04;
            let alpha = (100.0 - i as f32 * 14.0).max(0.0) as u8;
            let trail_end = center + Vec2::new(
                trail_angle.cos() * RADIUS,
                trail_angle.sin() * RADIUS,
            );
            painter.line_segment(
                [center, trail_end],
                Stroke::new(0.5, Color32::from_rgba_unmultiplied(0, 160, 0, alpha)),
            );
        }
    }

    fn paint_mouse_vector(
        &self,
        painter: &Painter,
        ctx: &egui::Context,
        radar_center: Pos2,
        screen: Rect,
    ) {
        let Some(mouse) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };

        let (delta, max_extent) = if self.relative_fcs {
            (mouse - radar_center, screen.size().length() * 0.5)
        } else {
            (mouse - screen.center(), screen.size().max_elem() * 0.5)
        };

        let screen_dist = delta.length();
        let theta = delta.y.atan2(delta.x);
        let r_norm = (screen_dist / max_extent).min(1.0);
        let r_radar = self.warp_radius(r_norm);

        let clamped = Vec2::new(theta.cos() * r_radar, theta.sin() * r_radar);
        let target = radar_center + clamped;

        let vec_color = if self.relative_fcs {
            Color32::from_rgb(255, 160, 40)
        } else {
            Color32::from_rgb(255, 40, 40)
        };

        painter.arrow(
            radar_center,
            clamped,
            Stroke::new(2.0, vec_color),
        );

        let blip_alpha = if r_norm >= 1.0 { 180u8 } else { 255 };
        painter.circle_filled(
            target,
            3.0,
            Color32::from_rgba_unmultiplied(vec_color.r(), vec_color.g(), vec_color.b(), blip_alpha),
        );

        let dist_pct = (r_norm * 100.0).min(999.0);
        painter.text(
            radar_center + Vec2::new(0.0, RADIUS + 14.0),
            Align2::CENTER_TOP,
            format!("{:.0}%", dist_pct),
            FontId::monospace(11.0),
            Color32::from_rgb(0, 180, 0),
        );
    }

    fn paint_range_rings_labels(&self, painter: &Painter, center: Pos2) {
        let label_color = Color32::from_rgba_unmultiplied(0, 140, 0, 160);
        let font = FontId::monospace(9.0);

        painter.text(center + Vec2::new(0.0, -(RADIUS + 4.0)), Align2::CENTER_BOTTOM, "N", font.clone(), label_color);
        painter.text(center + Vec2::new(0.0, RADIUS + 4.0), Align2::CENTER_TOP, "S", font.clone(), label_color);
        painter.text(center + Vec2::new(RADIUS + 4.0, 0.0), Align2::LEFT_CENTER, "E", font.clone(), label_color);
        painter.text(center + Vec2::new(-(RADIUS + 4.0), 0.0), Align2::RIGHT_CENTER, "W", font, label_color);
    }

    fn paint_fcs_button(&mut self, painter: &Painter, ctx: &egui::Context, radar_center: Pos2) {
        let active = self.relative_fcs;
        let time = ctx.input(|i| i.time) as f32;

        let btn_center = radar_center + Vec2::new(0.0, RADIUS + 42.0);
        let btn_size = Vec2::new(120.0, 28.0);
        let btn_rect = Rect::from_center_size(btn_center, btn_size);

        let glow_t = if active {
            (time * TAU * 1.2).sin() * 0.3 + 0.7
        } else {
            0.0
        };

        let border_alpha = if active { (glow_t * 255.0) as u8 } else { 80 };
        let border_color = if active {
            Color32::from_rgba_unmultiplied(255, 140, 0, border_alpha)
        } else {
            Color32::from_rgba_unmultiplied(180, 120, 40, 80)
        };

        let fill = if active {
            let a = (glow_t * 40.0) as u8;
            Color32::from_rgba_unmultiplied(40, 20, 0, a + 30)
        } else {
            Color32::from_rgba_unmultiplied(20, 15, 5, 40)
        };

        if active {
            let halo_alpha = (glow_t * 60.0) as u8;
            let halo_rect = btn_rect.expand(3.0);
            painter.rect_stroke(
                halo_rect,
                4.0,
                Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 140, 0, halo_alpha)),
                StrokeKind::Outside,
            );
        }

        painter.rect_filled(btn_rect, 3.0, fill);
        painter.rect_stroke(btn_rect, 3.0, Stroke::new(1.5, border_color), StrokeKind::Outside);

        let tri_center = Pos2::new(btn_rect.min.x + 14.0, btn_center.y);
        let tri_size = 7.0;
        let tri_points = vec![
            Pos2::new(tri_center.x, tri_center.y - tri_size),
            Pos2::new(tri_center.x - tri_size * 0.85, tri_center.y + tri_size * 0.6),
            Pos2::new(tri_center.x + tri_size * 0.85, tri_center.y + tri_size * 0.6),
        ];

        let tri_color = if active {
            Color32::from_rgba_unmultiplied(255, 160, 0, (glow_t * 255.0) as u8)
        } else {
            Color32::from_rgba_unmultiplied(180, 120, 40, 80)
        };

        painter.add(Shape::convex_polygon(
            tri_points.clone(),
            if active { Color32::from_rgba_unmultiplied(255, 140, 0, (glow_t * 80.0) as u8) } else { Color32::TRANSPARENT },
            Stroke::new(1.5, tri_color),
        ));

        let bang_color = if active {
            Color32::from_rgba_unmultiplied(255, 200, 50, (glow_t * 255.0) as u8)
        } else {
            Color32::from_rgba_unmultiplied(180, 120, 40, 80)
        };
        painter.text(
            Pos2::new(tri_center.x, tri_center.y + 1.0),
            Align2::CENTER_CENTER,
            "!",
            FontId::monospace(9.0),
            bang_color,
        );

        let text_color = if active {
            Color32::from_rgba_unmultiplied(255, 180, 40, (glow_t * 255.0) as u8)
        } else {
            Color32::from_rgba_unmultiplied(180, 130, 50, 120)
        };
        painter.text(
            Pos2::new(btn_center.x + 8.0, btn_center.y),
            Align2::CENTER_CENTER,
            "RELATIVE FCS",
            FontId::monospace(10.0),
            text_color,
        );

        let clicked = ctx.input(|i| {
            i.pointer.any_click()
                && i.pointer.interact_pos().map_or(false, |p| btn_rect.contains(p))
        });
        if clicked {
            self.relative_fcs = !self.relative_fcs;
        }

        if ctx.input(|i| i.pointer.hover_pos().map_or(false, |p| btn_rect.contains(p))) {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
    }
}

fn paint_polyline(painter: &Painter, points: &[Pos2], color: Color32, width: f32) {
    painter.add(epaint::PathShape::line(points.to_vec(), Stroke::new(width, color)));
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "AC3 Radar",
        options,
        Box::new(|_cc| Ok(Box::new(RadarApp::default()))),
    )
}
