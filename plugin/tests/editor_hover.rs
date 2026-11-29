//! The view sends a move to (-1, -1) when the pointer leaves it; that clears every hover.
use sp9ceverb::gui::Editor;
use sp9ceverb::plugin::Shared;

/// Largest difference of one colour channel between two frames.
fn max_diff(a: &[u32], b: &[u32]) -> u32 {
    a.iter().zip(b).map(|(p, q)| (0..4).map(|k| ((p >> (8 * k)) & 255).abs_diff((q >> (8 * k)) & 255)).max().unwrap_or(0)).max().unwrap_or(0)
}

#[test]
fn a_move_outside_the_view_clears_the_hover() {
    let mut editor = Editor::new(Shared::new());
    let plain = editor.render(1.0).pixels.clone();
    // The preset bar's next arrow, then a knob in the middle of the editor.
    for (x, y) in [(670.0, 84.0), (540.0, 400.0)] {
        editor.mouse_move(x, y);
        assert!(max_diff(&editor.render(1.0).pixels, &plain) > 16, "hovering at ({x}, {y}) draws nothing");
        editor.mouse_move(-1.0, -1.0);
        // Repainting one control's cell over the cached frame rounds by a level or two.
        let d = max_diff(&editor.render(1.0).pixels, &plain);
        assert!(d <= 3, "the hover at ({x}, {y}) stayed after the pointer left (channel difference {d})");
    }
}
