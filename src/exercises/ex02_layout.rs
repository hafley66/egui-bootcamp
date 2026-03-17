use egui::*;

// ============================================================================
// EXERCISE 2: Layout
//
// Learn: horizontal, vertical, Frame, spacing, Grid, ScrollArea
//
// React equivalent: flexbox via ui.horizontal/vertical,
// div with padding/border via Frame, CSS Grid via Grid.
// ============================================================================

/// 2a. Create a horizontal row of 5 buttons labeled "A" through "E".
///
/// Requirements:
/// - Use ui.horizontal()
/// - 5 buttons with single-letter labels
/// - Return how many buttons were clicked this frame (usually 0)
pub fn button_row(ui: &mut Ui) -> usize {
    let mut clicks = 0;

    // TODO: ui.horizontal(|ui| { for letter in ["A","B","C","D","E"] { ... } })

    clicks
}

/// 2b. Create a styled card with a dark background, rounded corners, and content.
///
/// Requirements:
/// - Frame with fill Color32::from_gray(30), rounding 8.0, inner_margin 16.0
/// - Inside: a heading "Card Title" and a label "Card body text goes here."
/// - Stroke: 1.0 width, Color32::from_gray(60)
pub fn styled_card(ui: &mut Ui) {
    // TODO: Frame::NONE.fill(...).rounding(...).inner_margin(...).stroke(...).show(ui, |ui| { ... })
}

/// 2c. Create a 3-column grid with headers and 2 data rows.
///
/// Grid contents:
///   Name    | Age | City
///   Alice   | 30  | Portland
///   Bob     | 25  | Seattle
///
/// Requirements:
/// - Use Grid::new("my_grid")
/// - Use ui.end_row() after each row
/// - Header row should be strong (bold)
pub fn data_grid(ui: &mut Ui) {
    // TODO: Grid::new("ex02_grid").striped(true).show(ui, |ui| { ... })
}

/// 2d. Create a scroll area containing 50 numbered labels.
///
/// Requirements:
/// - ScrollArea::vertical() with max_height 150.0
/// - Labels: "Item 0", "Item 1", ..., "Item 49"
pub fn scroll_list(ui: &mut Ui) {
    // TODO: ScrollArea::vertical().max_height(150.0).show(ui, |ui| { for i in 0..50 { ... } })
}

/// 2e. Nested layout: a horizontal split with a sidebar and main content.
///
/// Requirements:
/// - Left side (sidebar): vertical, width 100.0, 3 labels: "Nav 1", "Nav 2", "Nav 3"
/// - Right side (main): takes remaining width, contains a heading "Main Content"
/// - Sidebar has a darker background frame
pub fn sidebar_layout(ui: &mut Ui) {
    // TODO: ui.horizontal(|ui| {
    //     Frame with dark fill, fixed width for sidebar
    //     Then main content takes the rest
    // })
}

// ============================================================================
pub fn all(ui: &mut Ui) {
    ui.heading("Ex02: Layout");
    ui.separator();

    ui.label("2a: Button Row");
    let clicks = button_row(ui);
    if clicks > 0 {
        ui.label(format!("{clicks} button(s) clicked"));
    }
    ui.add_space(8.0);

    ui.label("2b: Styled Card");
    styled_card(ui);
    ui.add_space(8.0);

    ui.label("2c: Data Grid");
    data_grid(ui);
    ui.add_space(8.0);

    ui.label("2d: Scroll List");
    scroll_list(ui);
    ui.add_space(8.0);

    ui.label("2e: Sidebar Layout");
    sidebar_layout(ui);
}
