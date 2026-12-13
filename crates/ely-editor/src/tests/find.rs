use crate::{FindWidget, forms::TextInput, theme::Theme};
use gpui::{Entity, IntoElement, Render, TestAppContext, Window, div, prelude::*};
struct Host {
    query: Entity<TextInput>,
    replace: Entity<TextInput>,
}
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let find = FindWidget::new("find", &self.query, Some(0), 2)
            .replace(&self.replace)
            .on_toggle_replace(|_, _, _| {});
        div().size_full().child(find)
    }
}
#[gpui::test]
fn the_replace_field_starts_where_the_query_field_starts(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|window, cx| Host {
        query: cx.new(|cx| TextInput::new(window, cx)),
        replace: cx.new(|cx| TextInput::new(window, cx)),
    });
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    let query = cx
        .debug_bounds("find-query-field")
        .expect("the query field");
    let replace = cx
        .debug_bounds("find-replace-field")
        .expect("the replace field");
    assert_eq!(
        query.origin.x, replace.origin.x,
        "the replace field aligns with the query field"
    );
}
