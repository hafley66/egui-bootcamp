use egui::*;
use epaint::*;

// ============================================================================
// EXERCISE 1: Custom Shape Painting
//
// Learn: Painter, Shape types, coordinate system, layer_painter
//
// egui's Painter is the Canvas 2D API equivalent.
// All coordinates are in logical points (not pixels).
// On retina: 1 point = 2 pixels, but you don't care -- egui handles it.
// ============================================================================

/// 1a. Draw three circles in a horizontal row.
///
/// Requirements:
/// - 3 filled circles, each radius 20.0
/// - Colors: RED, GREEN, BLUE
/// - Y center: 40.0
/// - X centers: 40.0, 100.0, 160.0
/// - Return the Rect that bounds all three circles
pub fn three_circles(ui: &mut Ui) -> Rect {
    let painter = ui.painter();

    // TODO: Draw three filled circles using painter.circle_filled(center, radius, color)
    // Hint: Pos2::new(x, y) creates a point, Color32::RED etc for colors

    Rect::NOTHING // replace with bounding rect
}

/// 1b. Draw a cubic bezier curve from point A to point B.
///
/// Requirements:
/// - Start: (20, 100), End: (280, 100)
/// - Control points should arc upward: ctrl1 at (100, 20), ctrl2 at (200, 20)
/// - Stroke: 3.0 width, Color32::YELLOW
/// - No fill (Color32::TRANSPARENT)
pub fn bezier_curve(ui: &mut Ui) {
    let painter = ui.painter();

    // TODO: Create a CubicBezierShape and add it to the painter
    // Hint:
    //   let bezier = CubicBezierShape::from_points_stroke(
    //       [start, ctrl1, ctrl2, end],
    //       false,                          // closed
    //       Color32::TRANSPARENT,           // fill
    //       PathStroke::new(width, color),   // stroke
    //   );
    //   painter.add(Shape::CubicBezier(bezier));
}

/// 1c. Draw a dashed line from (20, 150) to (280, 150).
///
/// Requirements:
/// - Dash length: 10.0, gap length: 5.0
/// - Stroke: 2.0 width, Color32::WHITE
pub fn dashed_line(ui: &mut Ui) {
    let painter = ui.painter();

    // TODO: Use Shape::dashed_line() or Shape::dashed_line_many_colors()
    // Hint:
    //   let shapes = Shape::dashed_line(
    //       &[point_a, point_b],
    //       stroke,
    //       dash_length,
    //       gap_length,
    //   );
    //   painter.extend(shapes);
}

/// 1d. Draw an arrow from (20, 200) pointing right, length 100.
///
/// Requirements:
/// - Origin: Pos2::new(20.0, 200.0)
/// - Direction vector: Vec2::new(100.0, 0.0)
/// - Stroke: 2.0 width, Color32::LIGHT_BLUE
pub fn arrow(ui: &mut Ui) {
    let painter = ui.painter();

    // TODO: painter.arrow(origin, vec, stroke)
}

/// 1e. Draw text at position (20, 240).
///
/// Requirements:
/// - Text: "BOOTCAMP"
/// - Anchor: Align2::LEFT_TOP
/// - Font: FontId::proportional(24.0)
/// - Color: Color32::GOLD
pub fn painted_text(ui: &mut Ui) {
    let painter = ui.painter();

    // TODO: painter.text(pos, anchor, text, font_id, color)
}

// ============================================================================
// EXERCISE 1 COMBINED: Render all parts for the visual runner
// ============================================================================

pub fn all(ui: &mut Ui) {
    ui.heading("Ex01: Custom Shape Painting");
    ui.separator();

    // Allocate a drawing area
    let (rect, _response) = ui.allocate_exact_size(Vec2::new(300.0, 280.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(20));

    // Re-run each exercise within this allocated rect
    // (The exercises above use ui.painter() which paints in absolute coords.
    //  For the combined view, we offset everything into our allocated rect.)
    let offset = rect.min.to_vec2();
    let _ = three_circles(ui);
    bezier_curve(ui);
    dashed_line(ui);
    arrow(ui);
    painted_text(ui);
}
