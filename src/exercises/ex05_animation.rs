use egui::*;
use epaint::*;
use std::f32::consts::TAU;

// ============================================================================
// EXERCISE 5: Animation
//
// Learn: animate_bool, animate_value_with_time, manual lerp, easing,
//        staggered animations, continuous animation via time
//
// React equivalent: CSS transitions -> animate_bool,
// requestAnimationFrame -> ctx.request_repaint(),
// react-spring -> manual spring physics
// ============================================================================

#[derive(Default)]
pub struct Ex05State {
    pub toggle_on: bool,
    pub slider_target: f32,
    pub stagger_active: bool,
    pub pulse_active: bool,
}

/// 5a. Animated toggle.
///
/// Requirements:
/// - A button that toggles state.toggle_on
/// - A rect that slides horizontally: left when off, right when on
/// - Use ctx.animate_bool_with_time(id, state.toggle_on, 0.3) to get 0.0..1.0
/// - Lerp the rect's x position between 20.0 and 180.0
/// - Lerp the color between RED (off) and GREEN (on)
pub fn animated_toggle(ui: &mut Ui, state: &mut Ex05State) {
    if ui.button(if state.toggle_on { "Turn OFF" } else { "Turn ON" }).clicked() {
        state.toggle_on = !state.toggle_on;
    }

    let t = ui.ctx().animate_bool_with_time(Id::new("ex05_toggle"), state.toggle_on, 0.3);

    let (rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 40.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, Color32::from_gray(20));

    // TODO: lerp x from rect.left() + 20.0 to rect.left() + 180.0 using t
    // TODO: lerp color from RED to GREEN using t
    // Hint:
    //   let x = egui::lerp(left..=right, t);
    //   let color = Color32::from_rgb(
    //       (255.0 * (1.0 - t)) as u8,
    //       (255.0 * t) as u8,
    //       0,
    //   );
    //   painter.circle_filled(Pos2::new(x, rect.center().y), 15.0, color);
}

/// 5b. Value animation with slider.
///
/// Requirements:
/// - A slider from 0.0 to 300.0 controlling state.slider_target
/// - A circle whose x position smoothly follows the slider value
/// - Use ctx.animate_value_with_time(id, target, duration) with duration 0.5
pub fn smooth_follower(ui: &mut Ui, state: &mut Ex05State) {
    ui.add(Slider::new(&mut state.slider_target, 0.0..=300.0).text("Target X"));

    let animated_x = ui.ctx().animate_value_with_time(
        Id::new("ex05_follower"),
        state.slider_target,
        0.5,
    );

    let (rect, _) = ui.allocate_exact_size(Vec2::new(320.0, 50.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(15));

    // TODO: Draw circle at animated_x position
    // painter.circle_filled(Pos2::new(rect.left() + 10.0 + animated_x, rect.center().y), 10.0, Color32::LIGHT_BLUE);
}

/// 5c. Staggered animation -- 8 circles that animate in sequence.
///
/// Requirements:
/// - Button toggles state.stagger_active
/// - 8 circles in a row
/// - Each circle fades in with a 60ms stagger delay
/// - Use animate_bool_with_time per circle, but only flip the bool
///   after i * 0.06 seconds of "active" time
/// - Circle alpha goes from 0 (invisible) to 255 (solid)
pub fn staggered_circles(ui: &mut Ui, state: &mut Ex05State) {
    if ui.button(if state.stagger_active { "Hide" } else { "Show" }).clicked() {
        state.stagger_active = !state.stagger_active;
    }

    let (rect, _) = ui.allocate_exact_size(Vec2::new(300.0, 50.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(15));

    // TODO: for i in 0..8 {
    //     let id = Id::new("ex05_stagger").with(i);
    //     let t = ui.ctx().animate_bool_with_time(id, state.stagger_active, 0.2);
    //     let alpha = (t * 255.0) as u8;
    //     let x = rect.left() + 25.0 + i as f32 * 35.0;
    //     painter.circle_filled(
    //         Pos2::new(x, rect.center().y),
    //         12.0,
    //         Color32::from_rgba_unmultiplied(100, 200, 255, alpha),
    //     );
    // }
    //
    // Note: the stagger delay is the hard part.
    // Simple approach: each circle's target bool only flips after a delay.
    // Use ctx.input(|i| i.time) and store activation time.
}

/// 5d. Continuous animation -- pulsing ring (for the word-linker overlay).
///
/// Requirements:
/// - A circle that pulses: radius oscillates between 20.0 and 30.0
/// - Stroke width oscillates between 1.0 and 3.0
/// - Use ui.input(|i| i.time) for continuous time
/// - Use sin() for smooth oscillation
/// - Call ui.ctx().request_repaint() to keep animating
/// - Color: semi-transparent LIGHT_BLUE
pub fn pulsing_ring(ui: &mut Ui, state: &mut Ex05State) {
    if ui.button(if state.pulse_active { "Stop" } else { "Pulse" }).clicked() {
        state.pulse_active = !state.pulse_active;
    }

    let (rect, _) = ui.allocate_exact_size(Vec2::new(100.0, 100.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(15));

    if state.pulse_active {
        // TODO:
        // let time = ui.input(|i| i.time) as f32;
        // let pulse = (time * TAU * 0.8).sin() * 0.5 + 0.5; // 0..1
        // let radius = egui::lerp(20.0..=30.0, pulse);
        // let stroke_width = egui::lerp(1.0..=3.0, pulse);
        // painter.circle_stroke(
        //     rect.center(),
        //     radius,
        //     Stroke::new(stroke_width, Color32::LIGHT_BLUE),
        // );
        // ui.ctx().request_repaint();
    }
}

// ============================================================================
pub fn all(ui: &mut Ui, state: &mut Ex05State) {
    ui.heading("Ex05: Animation");
    ui.separator();

    ui.label("5a: Animated Toggle");
    animated_toggle(ui, state);
    ui.add_space(8.0);

    ui.label("5b: Smooth Follower");
    smooth_follower(ui, state);
    ui.add_space(8.0);

    ui.label("5c: Staggered Circles");
    staggered_circles(ui, state);
    ui.add_space(8.0);

    ui.label("5d: Pulsing Ring");
    pulsing_ring(ui, state);
}
