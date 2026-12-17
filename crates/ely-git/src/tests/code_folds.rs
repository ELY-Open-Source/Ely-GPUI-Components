//! Code blocks fold in a diff.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window,
    div, px,
};

use crate::{DiffLayout, DiffSide, DiffViewer, theme::Theme};

const OLD: &str = "CREATE TABLE users (\n    id INT,\n    name TEXT\n);\n";
const NEW: &str = "CREATE TABLE users (\n    id BIGINT,\n    name TEXT,\n    email TEXT\n);\n";
const CHANGED_OLD: &str =
    "export function createUser(input) {\n  const id = input.id;\n  return { id };\n}\n";
const CHANGED_NEW: &str =
    "export function buildUser(input) {\n  const id = Number(input.id);\n  return { id };\n}\n";

#[derive(Default)]
struct Clicks {
    folds: Vec<(DiffSide, usize)>,
}

struct FoldingCode {
    layout: DiffLayout,
    clicks: Rc<RefCell<Clicks>>,
}

impl Render for FoldingCode {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().w(px(760.0)).h(px(360.0)).child(
            DiffViewer::new("code-fold", "schema.sql", OLD, NEW)
                .headless()
                .layout(self.layout)
                .code_folds(true)
                .on_code_fold(move |side, line, _, _| {
                    clicks.borrow_mut().folds.push((side, line));
                }),
        )
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

struct PickingCode {
    layout: DiffLayout,
    folded: bool,
    picked: Rc<RefCell<usize>>,
    folds: Rc<RefCell<Clicks>>,
}

impl Render for PickingCode {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let picked = self.picked.clone();
        let folds = self.folds.clone();
        let viewer = DiffViewer::new("picking-code-fold", "src/user.js", CHANGED_OLD, CHANGED_NEW)
            .headless()
            .layout(self.layout)
            .code_folds(true)
            .folded_code(if self.folded {
                vec![(DiffSide::New, 1)]
            } else {
                Vec::new()
            })
            .on_code_fold(move |side, line, _, _| {
                folds.borrow_mut().folds.push((side, line));
            })
            .on_line(move |_, _, _, _| *picked.borrow_mut() += 1);
        div().w(px(760.0)).h(px(360.0)).child(viewer)
    }
}

#[gpui::test]
fn fold_controls_do_not_pick_the_line(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let picked = Rc::new(RefCell::new(0usize));
    let held = picked.clone();
    let (_, cx) = cx.add_window_view(|_, _| PickingCode {
        layout: DiffLayout::Split,
        folded: false,
        picked: held,
        folds: Rc::new(RefCell::new(Clicks::default())),
    });
    draw(cx);
    let toggle = cx
        .debug_bounds("diff-code-fold-new-1")
        .expect("changed header fold control draws");
    cx.simulate_click(toggle.center(), gpui::Modifiers::none());
    draw(cx);
    assert_eq!(*picked.borrow(), 0);
}

#[gpui::test]
fn fold_marker_draws_only_when_folded_and_does_not_pick(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let picked = Rc::new(RefCell::new(0usize));
    let folds = Rc::new(RefCell::new(Clicks::default()));
    let (view, cx) = cx.add_window_view(|_, _| PickingCode {
        layout: DiffLayout::Split,
        folded: true,
        picked: picked.clone(),
        folds: folds.clone(),
    });
    draw(cx);
    let marker = cx
        .debug_bounds("diff-code-fold-marker-new-1")
        .expect("split folded header draws its marker");
    cx.simulate_click(marker.center(), gpui::Modifiers::none());
    draw(cx);
    assert_eq!(folds.borrow().folds, [(DiffSide::New, 1)]);
    assert_eq!(*picked.borrow(), 0);
    view.update(cx, |view, cx| {
        view.layout = DiffLayout::Unified;
        cx.notify();
    });
    draw(cx);
    let marker = cx
        .debug_bounds("diff-code-fold-marker-new-1")
        .expect("unified folded header draws its marker");
    cx.simulate_click(marker.center(), gpui::Modifiers::none());
    draw(cx);
    assert_eq!(
        folds.borrow().folds,
        [(DiffSide::New, 1), (DiffSide::New, 1)]
    );
    assert_eq!(*picked.borrow(), 0);
    view.update(cx, |view, cx| {
        view.folded = false;
        cx.notify();
    });
    draw(cx);
    assert!(
        cx.debug_bounds("diff-code-fold-marker-new-1").is_none(),
        "expanded header has no marker"
    );
}

#[gpui::test]
fn code_folds_draw_and_answer_clicks(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let clicks = Rc::new(RefCell::new(Clicks::default()));
    let held = clicks.clone();
    let (view, cx) = cx.add_window_view(|_, _| FoldingCode {
        layout: DiffLayout::Split,
        clicks: held,
    });
    draw(cx);
    let toggle = cx
        .debug_bounds("diff-code-fold-new-1")
        .expect("split fold control draws");
    cx.simulate_click(toggle.center(), gpui::Modifiers::none());
    draw(cx);
    assert_eq!(clicks.borrow().folds, [(DiffSide::New, 1)]);
    view.update(cx, |view, cx| {
        view.layout = DiffLayout::Unified;
        cx.notify();
    });
    draw(cx);
    let toggle = cx
        .debug_bounds("diff-code-fold-new-1")
        .expect("unified fold control draws");
    cx.simulate_click(toggle.center(), gpui::Modifiers::none());
    draw(cx);
    assert_eq!(
        clicks.borrow().folds,
        [(DiffSide::New, 1), (DiffSide::New, 1)]
    );
}

struct StripCode(DiffLayout);

impl Render for StripCode {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(760.0)).h(px(360.0)).child(
            DiffViewer::new("strip-fold", "schema.sql", OLD, NEW)
                .headless()
                .layout(self.0)
                .code_folds(true)
                .gutter_strip(true),
        )
    }
}

/// Whether the new side's fold control for line 1 lies inside a drawn gutter strip named by `prefix`.
fn fold_inside_strip(layout: DiffLayout, prefix: &str, cx: &mut TestAppContext) -> bool {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(move |_, _| StripCode(layout));
    draw(cx);
    let control = cx
        .debug_bounds("diff-code-fold-new-1")
        .expect("the fold control draws");
    (0..20).any(|ix| {
        let selector: &'static str = Box::leak(format!("{prefix}{ix}").into_boxed_str());
        cx.debug_bounds(selector).is_some_and(|gutter| {
            gutter.left() <= control.left()
                && control.right() <= gutter.right()
                && gutter.top() <= control.top()
                && control.bottom() <= gutter.bottom()
        })
    })
}

#[gpui::test]
fn a_fold_control_sits_inside_the_gutter_strip(cx: &mut TestAppContext) {
    assert!(
        fold_inside_strip(DiffLayout::Unified, "diff-gutter-", cx),
        "unified"
    );
    assert!(
        fold_inside_strip(DiffLayout::Split, "diff-gutter-right-", cx),
        "split"
    );
}

struct FoldedOld(Rc<RefCell<Clicks>>);

impl Render for FoldedOld {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.0.clone();
        div().w(px(760.0)).h(px(360.0)).child(
            DiffViewer::new("folded-old", "schema.sql", OLD, NEW)
                .headless()
                .layout(DiffLayout::Split)
                .code_folds(true)
                .folded_code(vec![(DiffSide::Old, 1)])
                .on_code_fold(move |side, line, _, _| {
                    clicks.borrow_mut().folds.push((side, line));
                }),
        )
    }
}

#[gpui::test]
fn a_folded_old_header_keeps_its_control_in_split(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let clicks = Rc::new(RefCell::new(Clicks::default()));
    let (_, cx) = cx.add_window_view({
        let clicks = clicks.clone();
        move |_, _| FoldedOld(clicks)
    });
    draw(cx);
    let old = cx
        .debug_bounds("diff-code-fold-old-1")
        .expect("the old side's fold control draws");
    let new = cx
        .debug_bounds("diff-code-fold-new-1")
        .expect("the new side's fold control draws");
    assert!(old.right() < new.left(), "each sits on its own side");
    cx.simulate_click(old.center(), gpui::Modifiers::none());
    draw(cx);
    assert_eq!(clicks.borrow().folds, [(DiffSide::Old, 1)]);
}
