use egui::*;

// ============================================================================
// EXERCISE 3: State Management
//
// Learn: App struct as store, no useState/Redux needed, derived state,
//        ctx.data() for transient state, change detection
//
// React equivalent: useState -> struct fields, useReducer -> match on enum,
// Redux store -> your App struct, Context API -> ctx.data()
// ============================================================================

/// State for exercise 3. This IS your Redux store.
#[derive(Default)]
pub struct Ex03State {
    pub counter: i32,
    pub text_input: String,
    pub items: Vec<String>,
    pub selected_index: Option<usize>,
    // TODO 3c: Add a field to track the previous counter value for change detection
}

/// 3a. Counter with increment, decrement, and reset.
///
/// Requirements:
/// - Display the current counter value as a heading
/// - Three buttons: "+", "-", "Reset"
/// - "+" increments by 1, "-" decrements by 1, "Reset" sets to 0
pub fn counter(ui: &mut Ui, state: &mut Ex03State) {
    // TODO: ui.heading(state.counter.to_string());
    // TODO: ui.horizontal(|ui| { three buttons that mutate state.counter })
}

/// 3b. Text input that adds items to a list.
///
/// Requirements:
/// - A text input (text_edit_singleline) bound to state.text_input
/// - An "Add" button that pushes text_input into state.items and clears the input
/// - Display all items as labels
/// - Each item has a "x" button next to it that removes it
/// - Clicking an item label selects it (sets selected_index)
/// - Selected item is highlighted with a Frame
pub fn todo_list(ui: &mut Ui, state: &mut Ex03State) {
    // TODO: text input + add button
    // TODO: list items with remove button and selection highlighting

    // Hint for text input:
    //   let response = ui.text_edit_singleline(&mut state.text_input);
    //   if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) { ... }

    // Hint for selection highlight:
    //   let frame = if state.selected_index == Some(i) {
    //       Frame::NONE.fill(Color32::from_gray(40))
    //   } else {
    //       Frame::NONE
    //   };
}

/// 3c. Change detection -- display "Counter changed!" for 2 seconds after counter changes.
///
/// Requirements:
/// - Track the previous counter value
/// - When counter != prev_counter, record the change time
/// - Display "Counter changed!" label for 2 seconds after a change
/// - Use ctx.input(|i| i.time) for wall clock
///
/// This replaces useEffect(() => { ... }, [counter])
pub fn change_detector(ui: &mut Ui, state: &mut Ex03State) {
    // TODO: Compare state.counter with previous value
    // TODO: If changed, record time via ui.ctx().input(|i| i.time)
    // TODO: Show message if within 2 seconds of last change
    // TODO: ui.ctx().request_repaint_after(std::time::Duration::from_millis(100)) while message visible
}

/// 3d. Derived state -- display stats computed from state.items.
///
/// Requirements:
/// - Total items count
/// - Average character length of items (or "N/A" if empty)
/// - Longest item text
///
/// This replaces useMemo/Redux selectors. Just compute it.
pub fn derived_stats(ui: &mut Ui, state: &Ex03State) {
    // TODO: Compute and display stats from state.items
    // No caching needed -- these computations are trivial at 60fps
}

// ============================================================================
pub fn all(ui: &mut Ui, state: &mut Ex03State) {
    ui.heading("Ex03: State Management");
    ui.separator();

    ui.label("3a: Counter");
    counter(ui, state);
    ui.add_space(8.0);

    ui.label("3b: Todo List");
    todo_list(ui, state);
    ui.add_space(8.0);

    ui.label("3c: Change Detection");
    change_detector(ui, state);
    ui.add_space(8.0);

    ui.label("3d: Derived Stats");
    derived_stats(ui, state);
}
