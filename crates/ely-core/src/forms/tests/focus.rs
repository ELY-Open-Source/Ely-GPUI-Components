use gpui::{
    AppContext as _, Context, Entity, FocusHandle, InteractiveElement, IntoElement, Modifiers,
    ParentElement, Render, SharedString, Styled, TestAppContext, VisualTestContext, Window, div,
    point, px,
};

use super::setup;
use crate::{
    forms::{
        Choice, Combobox, Input, InputAddon, InputEvent, InputGroup, PasswordInput, Slider,
        TagInput, TextInput,
    },
    theme::{ControlSize, Theme},
};

fn frames(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

struct SteppedUnderRoot {
    root: FocusHandle,
    field: Entity<TextInput>,
}

impl Render for SteppedUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sizes = ["12", "18", "24"].map(|size| Choice::new(size, size));
        let box_ = Combobox::new("size", &self.field, sizes)
            .free()
            .size(ControlSize::Sm)
            .selected("18")
            .steps(|text, by| {
                let size = text.trim().parse::<i32>().ok()? + i32::from(by);
                Some(SharedString::from(size.to_string()))
            });
        div()
            .size_full()
            .track_focus(&self.root)
            .child(div().w(px(72.0)).child(box_))
    }
}

#[gpui::test]
fn clicking_a_combobox_gap_beside_the_text_opens_its_list_under_a_focused_ancestor(
    cx: &mut TestAppContext,
) {
    setup(cx);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, cx) = cx.add_window_view(|window, cx| SteppedUnderRoot {
        root: cx.focus_handle(),
        field: cx.new(|cx| TextInput::new(window, cx)),
    });
    cx.update(|window, _| window.activate_window());
    let (root, field) = view.read_with(cx, |view, _| (view.root.clone(), view.field.clone()));
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);

    let text = cx.debug_bounds("input-text").expect("input text draws");
    let up = cx.debug_bounds("combobox-step-up").expect("stepper draws");
    let gap = point((text.right() + up.left()) * 0.5, text.center().y);
    assert!(gap.x > text.right() && gap.x < up.left(), "clicks the gap");
    cx.simulate_mouse_move(gap, None, Modifiers::none());
    cx.simulate_click(gap, Modifiers::none());
    frames(cx);

    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(focused, "the field keeps focus");
    assert!(
        cx.debug_bounds("option-list").is_some(),
        "the dropdown opens"
    );
}

struct PlainComboboxUnderRoot {
    root: FocusHandle,
    field: Entity<TextInput>,
}

impl Render for PlainComboboxUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let fonts = ["Liberation Serif", "Inter"].map(|font| Choice::new(font, font));
        let box_ = Combobox::new("font", &self.field, fonts)
            .size(ControlSize::Sm)
            .selected("Liberation Serif");
        div()
            .size_full()
            .track_focus(&self.root)
            .child(div().w(px(160.0)).child(box_))
    }
}

#[gpui::test]
fn clicking_a_combobox_chevron_opens_its_list_under_a_focused_ancestor(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, cx) = cx.add_window_view(|window, cx| PlainComboboxUnderRoot {
        root: cx.focus_handle(),
        field: cx.new(|cx| TextInput::new(window, cx)),
    });
    cx.update(|window, _| window.activate_window());
    let (root, field) = view.read_with(cx, |view, _| (view.root.clone(), view.field.clone()));
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);

    let frame = cx.debug_bounds("input-root").expect("input frame draws");
    let text = cx.debug_bounds("input-text").expect("input text draws");
    let chevron = point((text.right() + frame.right()) * 0.5, frame.center().y);
    cx.simulate_mouse_move(chevron, None, Modifiers::none());
    cx.simulate_click(chevron, Modifiers::none());
    frames(cx);

    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(focused, "the field keeps focus");
    assert!(
        cx.debug_bounds("option-list").is_some(),
        "the dropdown opens"
    );
}

struct GroupUnderRoot {
    root: FocusHandle,
    field: Entity<TextInput>,
}

impl Render for GroupUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().track_focus(&self.root).child(
            div()
                .w(px(220.0))
                .child(InputGroup::new(&self.field).before(InputAddon::text("https://"))),
        )
    }
}

#[gpui::test]
fn clicking_an_input_group_addon_keeps_focus_under_a_focused_ancestor(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|window, cx| GroupUnderRoot {
        root: cx.focus_handle(),
        field: cx.new(|cx| TextInput::new(window, cx)),
    });
    cx.update(|window, _| window.activate_window());
    let (root, field) = view.read_with(cx, |view, _| (view.root.clone(), view.field.clone()));
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);

    let group = cx.debug_bounds("group-root").expect("group draws");
    let addon = point(group.left() + px(8.0), group.center().y);
    cx.simulate_mouse_move(addon, None, Modifiers::none());
    cx.simulate_click(addon, Modifiers::none());
    frames(cx);

    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(focused, "the group's field keeps focus");
}

struct TagsUnderRoot {
    root: FocusHandle,
}

impl Render for TagsUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tags = TagInput::new("tags", Vec::<SharedString>::new())
            .suggestions([Choice::new("rust", "Rust"), Choice::new("gpui", "GPUI")]);
        div()
            .size_full()
            .track_focus(&self.root)
            .child(div().w(px(220.0)).child(tags))
    }
}

#[gpui::test]
fn clicking_a_tag_input_frame_opens_suggestions_under_a_focused_ancestor(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, cx) = cx.add_window_view(|_, cx| TagsUnderRoot {
        root: cx.focus_handle(),
    });
    cx.update(|window, _| window.activate_window());
    let root = view.read_with(cx, |view, _| view.root.clone());
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);

    let frame = cx.debug_bounds("tag-input tags").expect("tag input draws");
    let edge = point(frame.right() - px(4.0), frame.center().y);
    cx.simulate_mouse_move(edge, None, Modifiers::none());
    cx.simulate_click(edge, Modifiers::none());
    frames(cx);

    let root_focused = cx.update(|window, _| root.is_focused(window));
    assert!(!root_focused, "the tag input keeps focus");
    cx.simulate_keystrokes("r");
    frames(cx);
    assert!(cx.debug_bounds("option-list").is_some(), "suggestions open");
}

struct SliderUnderRoot {
    root: FocusHandle,
}

impl Render for SliderUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().track_focus(&self.root).child(
            div()
                .w(px(200.0))
                .child(Slider::new("vol", 20.0).range(0.0, 100.0)),
        )
    }
}

#[gpui::test]
fn clicking_a_slider_track_keeps_focus_under_a_focused_ancestor(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, cx| SliderUnderRoot {
        root: cx.focus_handle(),
    });
    cx.update(|window, _| window.activate_window());
    let root = view.read_with(cx, |view, _| view.root.clone());
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);

    let slider = cx.debug_bounds("slider-root").expect("slider draws");
    let track = point(slider.left() + slider.size.width * 0.75, slider.center().y);
    cx.simulate_mouse_move(track, None, Modifiers::none());
    cx.simulate_click(track, Modifiers::none());
    frames(cx);

    let root_focused = cx.update(|window, _| root.is_focused(window));
    assert!(!root_focused, "the slider thumb keeps focus");
}

struct DisabledUnderRoot {
    root: FocusHandle,
    field: Entity<TextInput>,
    grouped: bool,
    submits: usize,
}

impl Render for DisabledUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let control = if self.grouped {
            InputGroup::new(&self.field)
                .before(InputAddon::text("https://"))
                .into_any_element()
        } else {
            Input::new(&self.field).into_any_element()
        };
        div()
            .size_full()
            .track_focus(&self.root)
            .child(div().w(px(220.0)).child(control))
    }
}

fn disabled_under_root(
    grouped: bool,
    cx: &mut TestAppContext,
) -> (Entity<DisabledUnderRoot>, &mut VisualTestContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let field = cx.new(|cx| {
            let mut field = TextInput::new(window, cx);
            field.set_disabled(true, cx);
            field
        });
        cx.subscribe(&field, |view: &mut DisabledUnderRoot, _, event, _| {
            if *event == InputEvent::Submit {
                view.submits += 1;
            }
        })
        .detach();
        DisabledUnderRoot {
            root: cx.focus_handle(),
            field,
            grouped,
            submits: 0,
        }
    });
    cx.update(|window, _| window.activate_window());
    let root = view.read_with(cx, |view, _| view.root.clone());
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);
    (view, cx)
}

fn press_leaves_a_disabled_field_unfocused(
    view: &Entity<DisabledUnderRoot>,
    at: gpui::Point<gpui::Pixels>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_click(at, Modifiers::none());
    frames(cx);
    let (root, field) = view.read_with(cx, |view, _| (view.root.clone(), view.field.clone()));
    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(!focused, "the disabled field takes no focus");
    assert!(
        cx.update(|window, _| root.is_focused(window)),
        "the ancestor keeps focus"
    );
    cx.simulate_keystrokes("enter");
    frames(cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.submits),
        0,
        "Enter submits nothing"
    );
}

#[gpui::test]
fn pressing_a_disabled_input_frame_leaves_the_field_unfocused(cx: &mut TestAppContext) {
    let (view, cx) = disabled_under_root(false, cx);
    let frame = cx.debug_bounds("input-root").expect("input frame draws");
    let text = cx.debug_bounds("input-text").expect("input text draws");
    let edge = point(frame.left() + px(2.0), frame.center().y);
    assert!(edge.x < text.left(), "presses the frame outside the text");
    press_leaves_a_disabled_field_unfocused(&view, edge, cx);
}

#[gpui::test]
fn pressing_a_disabled_input_group_addon_leaves_the_field_unfocused(cx: &mut TestAppContext) {
    let (view, cx) = disabled_under_root(true, cx);
    let group = cx.debug_bounds("group-root").expect("group draws");
    let addon = point(group.left() + px(8.0), group.center().y);
    press_leaves_a_disabled_field_unfocused(&view, addon, cx);
}

#[gpui::test]
fn pressing_a_combobox_stepper_steps_and_leaves_focus_where_it_was(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, cx) = cx.add_window_view(|window, cx| SteppedUnderRoot {
        root: cx.focus_handle(),
        field: cx.new(|cx| TextInput::new(window, cx)),
    });
    cx.update(|window, _| window.activate_window());
    let (root, field) = view.read_with(cx, |view, _| (view.root.clone(), view.field.clone()));
    cx.update(|window, cx| window.focus(&root, cx));
    frames(cx);

    let up = cx
        .debug_bounds("combobox-step-up")
        .expect("stepper draws")
        .center();
    cx.simulate_mouse_move(up, None, Modifiers::none());
    cx.simulate_click(up, Modifiers::none());
    frames(cx);

    assert_eq!(
        field.read_with(cx, |field, _| field.text().to_string()),
        "19"
    );
    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(!focused, "the stepper does not focus the field");
    assert!(
        cx.update(|window, _| root.is_focused(window)),
        "the ancestor keeps focus"
    );
}

struct PasswordUnderRoot {
    root: FocusHandle,
    field: Entity<TextInput>,
}

impl Render for PasswordUnderRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .track_focus(&self.root)
            .child(div().w(px(220.0)).child(PasswordInput::new(&self.field)))
    }
}

fn press_the_eye(
    focus_field_first: bool,
    cx: &mut TestAppContext,
) -> (FocusHandle, Entity<TextInput>, &mut VisualTestContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|window, cx| PasswordUnderRoot {
        root: cx.focus_handle(),
        field: cx.new(|cx| TextInput::new(window, cx).masked()),
    });
    cx.update(|window, _| window.activate_window());
    let (root, field) = view.read_with(cx, |view, _| (view.root.clone(), view.field.clone()));
    let first = if focus_field_first {
        field.read_with(cx, |field, _| field.focus().clone())
    } else {
        root.clone()
    };
    cx.update(|window, cx| window.focus(&first, cx));
    frames(cx);

    let frame = cx.debug_bounds("input-root").expect("input frame draws");
    let text = cx.debug_bounds("input-text").expect("input text draws");
    let eye = point((text.right() + frame.right()) * 0.5, frame.center().y);
    cx.simulate_mouse_move(eye, None, Modifiers::none());
    cx.simulate_click(eye, Modifiers::none());
    frames(cx);
    let masked = field.read_with(cx, |field, _| field.is_masked());
    assert!(!masked, "the press lands on the eye and shows the text");
    (root, field, cx)
}

#[gpui::test]
fn pressing_the_password_eye_leaves_an_unfocused_field_unfocused(cx: &mut TestAppContext) {
    let (root, field, cx) = press_the_eye(false, cx);
    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(!focused, "the eye does not focus the field");
    assert!(
        cx.update(|window, _| root.is_focused(window)),
        "the ancestor keeps focus"
    );
}

#[gpui::test]
fn pressing_the_password_eye_keeps_a_focused_field_focused(cx: &mut TestAppContext) {
    let (_, field, cx) = press_the_eye(true, cx);
    let focused = cx.update(|window, cx| field.read(cx).focus().is_focused(window));
    assert!(focused, "the field keeps focus through the eye");
}
