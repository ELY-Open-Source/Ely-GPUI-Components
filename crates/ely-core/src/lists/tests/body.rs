use gpui::{
    Context, InteractiveElement, IntoElement, Modifiers, Render, SharedString, Styled,
    TestAppContext, Window, div, px,
};

use super::{settle, setup};
use crate::lists::{ListItem, SelectableList};

/// Two rows, the first with a drawn body in place of its text column.
struct Bodies(Vec<SharedString>);

impl Render for Bodies {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let body = div()
            .debug_selector(|| "row-body".into())
            .h(px(16.0))
            .w_full();
        SelectableList::new("bodies")
            .selected(self.0.clone())
            .row(
                "custom",
                ListItem::new("custom", "Custom name")
                    .description("hidden description")
                    .body(body),
            )
            .row(
                "other",
                ListItem::new("other", "Other").description("~/other"),
            )
            .on_change(move |keys, _, cx| view.update(cx, |bodies, _| bodies.0 = keys.to_vec()))
            .w(px(240.0))
    }
}

#[gpui::test]
fn a_body_replaces_the_text_column_and_keeps_the_row_s_selectable(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Bodies(Vec::new()));
    settle(cx);
    let body = cx.debug_bounds("row-body").expect("its body");
    cx.simulate_click(body.center(), Modifiers::none());
    settle(cx);
    assert!(
        view.read_with(cx, |bodies, _| bodies.0 == [SharedString::from("custom")]),
        "a press on the body picks the row"
    );
    assert!(
        cx.debug_bounds("item-selected-Custom name").is_some(),
        "the selected row keeps its title-derived selector"
    );
    assert!(
        cx.debug_bounds("item-description-hidden description")
            .is_none()
    );
    assert!(cx.debug_bounds("item-description-~/other").is_some());
}
