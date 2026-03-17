use egui::*;
use egui_bootcamp::exercises::*;
use egui_bootcamp::*;

// ============================================================================
// Tests run headlessly via egui::Context::run() -- no window needed.
// Run: cargo test
//
// These verify that your exercise implementations produce the expected shapes.
// As you implement each TODO, the corresponding test should pass.
// ============================================================================

// -- Exercise 1: Shapes -------------------------------------------------------

#[test]
fn ex01a_three_circles_exist() {
    let (output, _ctx) = run_exercise_frame(|ui| {
        ex01_shapes::three_circles(ui);
    });
    let circles = count_shape_kind(&output, |s| matches!(s, Shape::Circle(_)));
    assert!(
        circles >= 3,
        "Expected at least 3 circles, found {circles}. Implement three_circles()!"
    );
}

#[test]
fn ex01a_three_circles_returns_bounding_rect() {
    let (_, ctx) = run_exercise_frame(|ui| {
        let rect = ex01_shapes::three_circles(ui);
        assert_ne!(
            rect,
            Rect::NOTHING,
            "three_circles() should return a non-empty bounding rect"
        );
        assert!(
            rect.width() > 100.0,
            "Bounding rect should span the three circles (width > 100), got {}",
            rect.width()
        );
    });
}

#[test]
fn ex01b_bezier_curve_exists() {
    let (output, _) = run_exercise_frame(|ui| {
        ex01_shapes::bezier_curve(ui);
    });
    let beziers = count_shape_kind(&output, |s| matches!(s, Shape::CubicBezier(_)));
    assert!(
        beziers >= 1,
        "Expected at least 1 cubic bezier, found {beziers}. Implement bezier_curve()!"
    );
}

#[test]
fn ex01d_arrow_exists() {
    let (output, _) = run_exercise_frame(|ui| {
        ex01_shapes::arrow(ui);
    });
    // Arrow draws a line + triangle, producing multiple shapes
    let shapes = extract_shapes(&output);
    let non_noop = shapes
        .iter()
        .filter(|s| !matches!(s, Shape::Noop | Shape::Rect(_)))
        .count();
    assert!(
        non_noop >= 1,
        "Expected arrow shapes, found {non_noop} non-trivial shapes. Implement arrow()!"
    );
}

#[test]
fn ex01e_painted_text_exists() {
    let (output, _) = run_exercise_frame(|ui| {
        ex01_shapes::painted_text(ui);
    });
    let texts = count_shape_kind(&output, |s| matches!(s, Shape::Text(_)));
    assert!(
        texts >= 1,
        "Expected painted text, found {texts}. Implement painted_text()!"
    );
}

// -- Exercise 2: Layout -------------------------------------------------------

#[test]
fn ex02a_button_row_has_five_buttons() {
    // We can't easily count buttons in headless mode, but we can verify the function runs
    let (output, _) = run_exercise_frame(|ui| {
        let clicks = ex02_layout::button_row(ui);
        // No clicks in headless mode
        assert_eq!(clicks, 0);
    });
    // If it produced any output shapes, the layout ran
    let shapes = extract_shapes(&output);
    assert!(
        shapes.len() > 5,
        "Button row should produce shapes for 5 buttons, got {} total shapes",
        shapes.len()
    );
}

#[test]
fn ex02b_styled_card_has_frame() {
    let (output, _) = run_exercise_frame(|ui| {
        ex02_layout::styled_card(ui);
    });
    // A styled card should have at least a filled rect (the frame background)
    let rects = count_shape_kind(&output, |s| matches!(s, Shape::Rect(_)));
    assert!(
        rects >= 1,
        "Styled card should have a rect background, found {rects}. Implement styled_card()!"
    );
}

#[test]
fn ex02c_data_grid_produces_output() {
    let (output, _) = run_exercise_frame(|ui| {
        ex02_layout::data_grid(ui);
    });
    let texts = count_shape_kind(&output, |s| matches!(s, Shape::Text(_)));
    assert!(
        texts >= 9,
        "Grid should have 9 cells (3 headers + 6 data), got {texts} text shapes. Implement data_grid()!"
    );
}

#[test]
fn ex02d_scroll_list_produces_output() {
    let (output, _) = run_exercise_frame(|ui| {
        ex02_layout::scroll_list(ui);
    });
    // ScrollArea with 50 items should produce text shapes (at least visible ones)
    let texts = count_shape_kind(&output, |s| matches!(s, Shape::Text(_)));
    assert!(
        texts >= 1,
        "Scroll list should produce text, found {texts}. Implement scroll_list()!"
    );
}

// -- Exercise 3: State ---------------------------------------------------------

#[test]
fn ex03a_counter_increments() {
    let mut state = ex03_state::Ex03State::default();
    assert_eq!(state.counter, 0);

    // We can't click buttons headlessly, but we can test the state logic directly
    state.counter += 1;
    assert_eq!(state.counter, 1);

    state.counter -= 1;
    assert_eq!(state.counter, 0);
}

#[test]
fn ex03b_todo_list_add_remove() {
    let mut state = ex03_state::Ex03State::default();
    state.text_input = "Test item".to_string();
    state.items.push(state.text_input.clone());
    state.text_input.clear();

    assert_eq!(state.items.len(), 1);
    assert_eq!(state.items[0], "Test item");
    assert!(state.text_input.is_empty());

    state.items.remove(0);
    assert!(state.items.is_empty());
}

#[test]
fn ex03d_derived_stats() {
    let state = ex03_state::Ex03State {
        items: vec!["hello".into(), "world".into(), "bootcamp".into()],
        ..Default::default()
    };

    let total = state.items.len();
    assert_eq!(total, 3);

    let avg_len: f32 = state.items.iter().map(|s| s.len() as f32).sum::<f32>() / total as f32;
    assert!((avg_len - 6.0).abs() < 0.1); // (5 + 5 + 8) / 3 = 6.0

    let longest = state.items.iter().max_by_key(|s| s.len()).unwrap();
    assert_eq!(longest, "bootcamp");
}

// -- Exercise 4: Interaction ---------------------------------------------------

#[test]
fn ex04a_drag_position_updates() {
    let mut state = ex04_interaction::Ex04State::default();
    state.drag_pos = Some(Pos2::new(100.0, 100.0));

    // Simulate drag delta
    let delta = Vec2::new(10.0, -5.0);
    if let Some(pos) = &mut state.drag_pos {
        *pos += delta;
    }

    assert_eq!(state.drag_pos, Some(Pos2::new(110.0, 95.0)));
}

// -- Exercise 5: Animation ----------------------------------------------------

#[test]
fn ex05a_toggle_animation_range() {
    // Test that animate_bool returns values in 0..1 range
    let ctx = egui::Context::default();
    let id = Id::new("test_toggle");

    // First frame: value should be 0.0 (off)
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        let t = ctx.animate_bool_with_time(id, false, 0.3);
        assert!((0.0..=1.0).contains(&t), "Animation value {t} out of range");
    });

    // Toggle on: value should start moving toward 1.0
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        let t = ctx.animate_bool_with_time(id, true, 0.3);
        assert!((0.0..=1.0).contains(&t), "Animation value {t} out of range");
    });
}

// -- Exercise 6: Overlay -------------------------------------------------------

#[test]
fn ex06_word_positions_initialize() {
    let mut state = ex06_overlay::Ex06State::default();
    assert!(state.word_positions.is_empty());

    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
    state.ensure_positions(rect);

    assert_eq!(state.word_positions.len(), 5);
    // All positions should be within the rect
    for pos in &state.word_positions {
        assert!(
            rect.contains(*pos),
            "Position {:?} outside rect {:?}",
            pos,
            rect
        );
    }
}

#[test]
fn ex06_connecting_curves_produce_beziers() {
    let mut state = ex06_overlay::Ex06State {
        active: true,
        word_positions: vec![
            Pos2::new(50.0, 50.0),
            Pos2::new(200.0, 50.0),
            Pos2::new(150.0, 150.0),
        ],
    };

    let (output, _) = run_exercise_frame(|ui| {
        ex06_overlay::connecting_curves(ui, &mut state);
    });

    let beziers = count_shape_kind(&output, |s| matches!(s, Shape::CubicBezier(_)));
    assert!(
        beziers >= 2,
        "Expected 2 bezier curves (origin to 2 targets), found {beziers}. Implement connecting_curves()!"
    );
}

#[test]
fn ex06_pulsing_markers_produce_circles() {
    let mut state = ex06_overlay::Ex06State {
        active: true,
        word_positions: vec![
            Pos2::new(50.0, 50.0),
            Pos2::new(200.0, 50.0),
        ],
    };

    let (output, _) = run_exercise_frame(|ui| {
        ex06_overlay::pulsing_markers(ui, &mut state, 0.5);
    });

    let circles = count_shape_kind(&output, |s| matches!(s, Shape::Circle(_)));
    assert!(
        circles >= 2,
        "Expected circles at each word position, found {circles}. Implement pulsing_markers()!"
    );
}
