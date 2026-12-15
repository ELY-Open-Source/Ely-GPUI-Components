//! Tabs that expand to the editor's stops.

use gpui::{Bounds, EntityInputHandler as _, TestAppContext, px};

use super::{super::CodeEditor, InlayHint, editor};
use crate::theme::Theme;

#[gpui::test]
#[should_panic(expected = "a tab spans at most 256 columns")]
fn a_tab_wider_than_any_row_is_refused(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    cx.add_window_view(|window, cx| CodeEditor::new("\tx", window, cx).tab_size(usize::MAX));
}

#[gpui::test]
fn the_imes_box_for_a_tab_ends_before_a_hint_after_it(cx: &mut TestAppContext) {
    let (editor, cx) = editor("\tx", cx);
    editor.update(cx, |editor, cx| {
        editor.set_inlay_hints(
            vec![InlayHint {
                offset: 1,
                text: ": i32".into(),
            }],
            cx,
        );
    });
    cx.run_until_parked();
    let (bounds, advance, tab) = editor.update_in(cx, |editor, window, cx| {
        let bounds = editor.bounds_for_range(0..1, Bounds::default(), window, cx);
        (bounds, editor.metrics.advance, editor.options.tab)
    });
    let width = bounds.expect("the tab drawn").size.width;
    let wanted = advance * tab as f32;
    assert!((width - wanted).abs() < px(0.5), "{width:?} for {wanted:?}");
}
