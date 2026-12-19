use super::*;

pub(super) struct FoldControls<'a> {
    pub(super) id: &'a ElementId,
    pub(super) handler: Option<OnCodeFold>,
    pub(super) label: &'a SharedString,
    pub(super) width: Pixels,
    pub(super) colors: &'a crate::theme::Palette,
    pub(super) leading: f32,
}

impl FoldControls<'_> {
    pub(super) fn control(
        &self,
        side: DiffSide,
        line: usize,
        folded: bool,
        cx: &App,
    ) -> AnyElement {
        let label = match side {
            DiffSide::Old => "old",
            DiffSide::New => "new",
        };
        let disclosure = Disclosure::new(
            (self.id.clone(), format!("code-fold-{label}-{line}")),
            !folded,
        )
        .size(IconSize::Xs)
        .color(self.colors.fg_subtle);
        let slot = div()
            .id((self.id.clone(), format!("code-fold-slot-{label}-{line}")))
            .debug_selector(move || format!("diff-code-fold-{label}-{line}"))
            .flex_none()
            .w(self.width)
            .h_full()
            .flex()
            .justify_center()
            .items_center()
            .child(disclosure);
        match self.handler.clone() {
            Some(handler) => slot
                .role(Role::Button)
                .aria_label(self.label.clone())
                .aria_expanded(!folded)
                .tab_index(0)
                .border_1()
                .border_color(transparent_black())
                .focus_ring(cx)
                .cursor_pointer()
                .hover(|slot| slot.bg(self.colors.hover))
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    handler(side, line, window, cx);
                })
                .into_any_element(),
            None => slot
                .role(Role::Label)
                .aria_label(self.label.clone())
                .into_any_element(),
        }
    }

    pub(super) fn marker(&self, side: DiffSide, line: usize, cx: &App) -> AnyElement {
        let label = match side {
            DiffSide::Old => "old",
            DiffSide::New => "new",
        };
        let marker = fold_marker(cx.theme())
            .line_height(relative(self.leading * 0.8))
            .id((self.id.clone(), format!("code-fold-marker-{label}-{line}")))
            .debug_selector(move || format!("diff-code-fold-marker-{label}-{line}"))
            .flex_none();
        match self.handler.clone() {
            Some(handler) => marker
                .role(Role::Button)
                .aria_label(self.label.clone())
                .aria_expanded(false)
                .tab_index(0)
                .border_1()
                .border_color(transparent_black())
                .focus_ring(cx)
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    handler(side, line, window, cx);
                })
                .into_any_element(),
            None => marker
                .role(Role::Label)
                .aria_label(self.label.clone())
                .into_any_element(),
        }
    }
}
