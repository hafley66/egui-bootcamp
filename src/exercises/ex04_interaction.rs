use egui::*;

// ============================================================================
// EXERCISE 4: Interaction & Input
//
// Learn: Response, Sense, drag, hover, keyboard, pointer
//
// React equivalent: onClick/onHover/onDrag -> Response methods,
// addEventListener -> ctx.input(), no event bubbling
// ============================================================================

#[derive(Default)]
pub struct Ex04State {
    pub drag_pos: Option<Pos2>,
    pub drag_color: Color32,
    pub hover_count: u32,
    pub key_log: Vec<String>,
}

/// 4a. Draggable circle.
///
/// Requirements:
/// - Draw a filled circle at state.drag_pos (default to center of available rect)
/// - Circle radius: 25.0
/// - Sense::drag() on the allocated rect
/// - When dragged, update drag_pos by response.drag_delta()
/// - When hovered, draw a highlight ring around the circle
/// - When actively dragging, change color to LIGHT_GREEN
pub fn draggable_circle(ui: &mut Ui, state: &mut Ex04State) {
    let available = ui.available_rect_before_wrap();
    let size = Vec2::new(available.width().min(300.0), 200.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::drag());

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(15));

    // Initialize position to center if not set
    let pos = state.drag_pos.get_or_insert(rect.center());

    // TODO: if response.dragged() { update *pos by response.drag_delta() }
    // TODO: clamp pos to stay within rect
    // TODO: choose color based on response.dragged() vs default
    // TODO: painter.circle_filled(*pos, 25.0, color)
    // TODO: if response.hovered() { painter.circle_stroke(*pos, 27.0, Stroke::new(2.0, Color32::WHITE)) }
}

/// 4b. Hover tracker.
///
/// Requirements:
/// - A 200x60 rect that responds to hover
/// - When hovered, increment state.hover_count (once per hover-enter, not per frame)
/// - Display the hover count
/// - Change background color when hovered
///
/// Hint: hover-enter detection is tricky in immediate mode.
/// response.hovered() is true every frame while hovering.
/// Use ctx.data() to track whether we were hovered last frame.
pub fn hover_tracker(ui: &mut Ui, state: &mut Ex04State) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(200.0, 60.0), Sense::hover());

    let painter = ui.painter_at(rect);

    // TODO: Detect hover-enter (transition from not-hovered to hovered)
    // Hint:
    //   let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(Id::new("ex04_was_hovered")).unwrap_or(false));
    //   if response.hovered() && !was_hovered { state.hover_count += 1; }
    //   ui.ctx().data_mut(|d| d.insert_temp(Id::new("ex04_was_hovered"), response.hovered()));

    let bg = if response.hovered() {
        Color32::from_gray(50)
    } else {
        Color32::from_gray(25)
    };
    painter.rect_filled(rect, 4.0, bg);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("Hover entries: {}", state.hover_count),
        FontId::proportional(16.0),
        Color32::WHITE,
    );
}

/// 4c. Keyboard logger.
///
/// Requirements:
/// - Display the last 10 keys pressed
/// - Use ctx.input(|i| i.events) to find Event::Key events
/// - Only log key presses (pressed: true), not releases
/// - Display as a vertical list of strings
pub fn key_logger(ui: &mut Ui, state: &mut Ex04State) {
    // TODO: ctx.input(|i| { for event in &i.events { if let Event::Key { key, pressed: true, .. } = event { ... } } })
    // TODO: push to state.key_log, keep last 10
    // TODO: display as labels

    ui.label("Press keys to see them logged here");
    for entry in state.key_log.iter().rev().take(10) {
        ui.monospace(entry);
    }
}

/// 4d. Right-click context menu.
///
/// Requirements:
/// - A 200x100 rect
/// - Right-click shows a context menu with 3 options: "Red", "Green", "Blue"
/// - Clicking an option changes state.drag_color
/// - The rect fills with the selected color
pub fn context_menu(ui: &mut Ui, state: &mut Ex04State) {
    if state.drag_color == Color32::default() {
        state.drag_color = Color32::from_gray(60);
    }

    let (rect, response) = ui.allocate_exact_size(Vec2::new(200.0, 100.0), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, state.drag_color);
    painter.text(rect.center(), Align2::CENTER_CENTER, "Right-click me", FontId::proportional(14.0), Color32::WHITE);

    // TODO: response.context_menu(|ui| {
    //     if ui.button("Red").clicked() { state.drag_color = Color32::RED; ui.close_menu(); }
    //     ...
    // });
}

// ============================================================================
pub fn all(ui: &mut Ui, state: &mut Ex04State) {
    ui.heading("Ex04: Interaction & Input");
    ui.separator();

    ui.label("4a: Draggable Circle");
    draggable_circle(ui, state);
    ui.add_space(8.0);

    ui.label("4b: Hover Tracker");
    hover_tracker(ui, state);
    ui.add_space(8.0);

    ui.label("4c: Key Logger");
    key_logger(ui, state);
    ui.add_space(8.0);

    ui.label("4d: Context Menu");
    context_menu(ui, state);
}
