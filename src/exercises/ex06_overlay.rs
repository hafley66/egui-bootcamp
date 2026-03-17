use egui::*;
use epaint::*;
use std::f32::consts::TAU;

// ============================================================================
// EXERCISE 6: Overlay Painting (Word-Linker Patterns)
//
// Learn: layer_painter, set_clip_rect, CubicBezierShape fan-out,
//        transparent background, connecting points with curves
//
// This exercise simulates the word-linker's rendering layer:
// given a set of word positions, draw pulsing circles at each
// and curved lines connecting them.
// ============================================================================

#[derive(Default)]
pub struct Ex06State {
    pub active: bool,
    pub word_positions: Vec<Pos2>,
}

impl Ex06State {
    pub fn ensure_positions(&mut self, rect: Rect) {
        if self.word_positions.is_empty() {
            // Simulate found word positions
            self.word_positions = vec![
                Pos2::new(rect.left() + 50.0, rect.top() + 40.0),
                Pos2::new(rect.left() + 250.0, rect.top() + 80.0),
                Pos2::new(rect.left() + 150.0, rect.top() + 180.0),
                Pos2::new(rect.left() + 320.0, rect.top() + 200.0),
                Pos2::new(rect.left() + 80.0, rect.top() + 250.0),
            ];
        }
    }
}

/// 6a. Draw pulsing circles at each word position.
///
/// Requirements:
/// - For each position in state.word_positions, draw a pulsing circle
/// - Pulse: radius oscillates 6..12, stroke width 1..3
/// - Each circle has a phase offset so they don't all pulse in sync
/// - Color: LIGHT_BLUE with varying alpha
/// - Draw a small label "word" below each circle
pub fn pulsing_markers(ui: &mut Ui, state: &mut Ex06State, time: f32) {
    let painter = ui.painter();

    for (i, &pos) in state.word_positions.iter().enumerate() {
        let phase_offset = i as f32 * 0.4;
        let pulse = ((time * TAU * 0.8 + phase_offset).sin() * 0.5 + 0.5); // 0..1

        // TODO: compute radius and stroke_width from pulse
        // TODO: painter.circle_stroke(pos, radius, Stroke::new(stroke_width, color))
        // TODO: painter.text below the circle
    }
}

/// 6b. Draw cubic bezier curves connecting the origin (first position) to all others.
///
/// Requirements:
/// - Origin = word_positions[0]
/// - For each other position, draw a CubicBezierShape
/// - Control points should arc perpendicular to the line between origin and target
/// - Fan out: parallel curves should not overlap. Offset control points by index.
/// - Stroke: 2.0 width, semi-transparent color
pub fn connecting_curves(ui: &mut Ui, state: &mut Ex06State) {
    if state.word_positions.len() < 2 {
        return;
    }

    let painter = ui.painter();
    let origin = state.word_positions[0];
    let targets = &state.word_positions[1..];
    let n = targets.len();

    for (i, &target) in targets.iter().enumerate() {
        // TODO: Compute control points with fan-out offset
        //
        // let midpoint = Pos2::new(
        //     (origin.x + target.x) / 2.0,
        //     (origin.y + target.y) / 2.0,
        // );
        // let dx = target.x - origin.x;
        // let dy = target.y - origin.y;
        // let len = (dx * dx + dy * dy).sqrt().max(1.0);
        // let nx = -dy / len;  // perpendicular normal
        // let ny = dx / len;
        //
        // let spread = 20.0;
        // let offset = (i as f32 - (n - 1) as f32 / 2.0) * spread;
        //
        // let ctrl1 = Pos2::new(
        //     midpoint.x + nx * offset - dx * 0.15,
        //     midpoint.y + ny * offset - dy * 0.15,
        // );
        // let ctrl2 = Pos2::new(
        //     midpoint.x + nx * offset + dx * 0.15,
        //     midpoint.y + ny * offset + dy * 0.15,
        // );
        //
        // let bezier = CubicBezierShape::from_points_stroke(
        //     [origin, ctrl1, ctrl2, target],
        //     false,
        //     Color32::TRANSPARENT,
        //     PathStroke::new(2.0, Color32::from_rgba_unmultiplied(100, 200, 255, 120)),
        // );
        // painter.add(Shape::CubicBezier(bezier));
    }
}

/// 6c. Animated curve drawing -- curves grow from origin to target.
///
/// Requirements:
/// - When state.active transitions to true, curves animate outward
/// - Use animate_bool_with_time per curve with staggered delay
/// - At t=0 the curve endpoint is at origin, at t=1 it's at target
/// - Lerp the endpoint and control points
pub fn animated_curves(ui: &mut Ui, state: &mut Ex06State, time: f32) {
    if state.word_positions.len() < 2 {
        return;
    }

    let painter = ui.painter();
    let origin = state.word_positions[0];
    let targets = &state.word_positions[1..];

    for (i, &target) in targets.iter().enumerate() {
        let id = Id::new("ex06_curve_anim").with(i);
        let t = ui.ctx().animate_bool_with_time(id, state.active, 0.4);

        // TODO: Lerp target position from origin to actual target using t
        // let animated_target = Pos2::new(
        //     egui::lerp(origin.x..=target.x, t),
        //     egui::lerp(origin.y..=target.y, t),
        // );
        // Then draw the bezier to animated_target instead of target
    }
}

/// 6d. Full overlay simulation.
///
/// Requirements:
/// - Transparent background (just the allocated rect with very low alpha)
/// - Click anywhere to add a new word position
/// - First click is the origin (drawn as a larger pulsing circle)
/// - Subsequent clicks add targets
/// - Curves + pulsing markers + animation all working together
/// - "Clear" button resets everything
pub fn full_overlay(ui: &mut Ui, state: &mut Ex06State) {
    ui.horizontal(|ui| {
        if ui.button(if state.active { "Deactivate" } else { "Activate" }).clicked() {
            state.active = !state.active;
        }
        if ui.button("Clear").clicked() {
            state.word_positions.clear();
            state.active = false;
        }
        ui.label(format!("{} points", state.word_positions.len()));
    });

    let (rect, response) = ui.allocate_exact_size(Vec2::new(400.0, 300.0), Sense::click());
    let painter = ui.painter_at(rect);

    // Dark background to simulate overlay
    painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(10, 10, 20, 200));

    // TODO: if response.clicked() {
    //     if let Some(pos) = response.interact_pointer_pos() {
    //         state.word_positions.push(pos);
    //         if state.word_positions.len() >= 2 { state.active = true; }
    //     }
    // }

    let time = ui.input(|i| i.time) as f32;

    if state.active && state.word_positions.len() >= 2 {
        // Draw curves
        connecting_curves(ui, state);
        // Draw markers
        pulsing_markers(ui, state, time);
        ui.ctx().request_repaint();
    } else if !state.word_positions.is_empty() {
        // Draw just the markers without curves
        pulsing_markers(ui, state, time);
        ui.ctx().request_repaint();
    }

    // Instructions
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 15.0),
        Align2::CENTER_BOTTOM,
        "Click to place word markers. First = origin.",
        FontId::proportional(12.0),
        Color32::from_gray(120),
    );
}

// ============================================================================
pub fn all(ui: &mut Ui, state: &mut Ex06State) {
    ui.heading("Ex06: Overlay Painting");
    ui.separator();

    let available = ui.available_rect_before_wrap();
    state.ensure_positions(Rect::from_min_size(available.min, Vec2::new(400.0, 300.0)));

    ui.label("6d: Full Overlay (click to add points)");
    full_overlay(ui, state);
}
