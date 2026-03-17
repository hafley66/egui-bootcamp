pub mod exercises;

/// Run a single frame of an exercise function headlessly.
/// Returns the full list of clipped shapes that egui would render.
pub fn run_exercise_frame(
    exercise: impl FnOnce(&mut egui::Ui),
) -> (egui::FullOutput, egui::Context) {
    let ctx = egui::Context::default();
    let exercise = std::cell::Cell::new(Some(exercise));
    let output = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                if let Some(f) = exercise.take() {
                    f(ui);
                }
            });
    });
    (output, ctx)
}

/// Extract all Shape variants from a frame's output.
pub fn extract_shapes(output: &egui::FullOutput) -> Vec<&egui::Shape> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| shape_leaves(&clipped.shape))
        .collect()
}

fn shape_leaves(shape: &egui::Shape) -> Vec<&egui::Shape> {
    match shape {
        egui::Shape::Vec(shapes) => shapes.iter().flat_map(shape_leaves).collect(),
        other => vec![other],
    }
}

/// Count shapes of a specific kind in the output.
pub fn count_shape_kind(output: &egui::FullOutput, predicate: impl Fn(&egui::Shape) -> bool) -> usize {
    extract_shapes(output).iter().filter(|s| predicate(s)).count()
}
