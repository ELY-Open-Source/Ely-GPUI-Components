use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, App, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*,
};

use crate::{
    buttons::{Button, ButtonVariant},
    forms::Run,
    i18n,
    motion::{self, ProgressBar},
    primitives::{Icon, IconName},
    theme::{ActiveTheme, ControlSize, IconSize, TextSize},
    typography::tabular,
};

type OnKey = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A first thing to do: its key, its title, a line on it, and whether it is done.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupTask {
    /// Tells it apart from the others.
    pub key: SharedString,
    /// What it asks.
    pub title: SharedString,
    /// A line on it.
    pub body: SharedString,
    /// Whether it is done.
    pub done: bool,
}

/// First things to do in a new app: how many are done, in words and a bar in as many parts; each task with its line and Start while not done, done ones struck through. The check eases in as a task gets done. Once all are, it says so and, with `on_dismiss`, offers Hide.
///
/// ```
/// use ely_onboarding::{SetupChecklist, SetupTask};
///
/// let tasks = [
///     SetupTask { key: "profile".into(), title: "Add a picture".into(), body: "So your team knows you.".into(), done: true },
///     SetupTask { key: "invite".into(), title: "Invite your team".into(), body: "Work goes better together.".into(), done: false },
/// ];
/// let checklist = SetupChecklist::new("setup", "Get started", tasks, |_key, _, _| {}).on_dismiss(|_, _| {});
/// ```
#[derive(IntoElement)]
pub struct SetupChecklist {
    id: ElementId,
    title: SharedString,
    tasks: Vec<SetupTask>,
    on_start: OnKey,
    on_dismiss: Option<Run>,
}

impl SetupChecklist {
    /// A checklist under `id` titled `title` of `tasks`; `on_start` gets the key of a task to start; panics on fewer than two tasks.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        tasks: impl IntoIterator<Item = SetupTask>,
        on_start: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        let tasks: Vec<SetupTask> = tasks.into_iter().collect();
        assert!(
            tasks.len() >= 2,
            "a setup checklist needs two tasks, got {}",
            tasks.len()
        );
        Self {
            id: id.into(),
            title: title.into(),
            tasks,
            on_start: Rc::new(on_start),
            on_dismiss: None,
        }
    }

    /// Shows Hide once every task is done.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SetupChecklist {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let on_start = self.on_start;
        let (done, all) = (
            self.tasks.iter().filter(|task| task.done).count(),
            self.tasks.len(),
        );
        let tally = i18n::text(
            cx,
            "onboarding.checklist.tally",
            &[("done", &done.to_string()), ("all", &all.to_string())],
        );
        let start_label = i18n::text(cx, "onboarding.checklist.start", &[]);
        let finished_label = i18n::text(cx, "onboarding.checklist.finished", &[]);
        let hide_label = i18n::text(cx, "onboarding.checklist.hide", &[]);
        let turns: Vec<usize> = self
            .tasks
            .iter()
            .map(|task| {
                motion::changes(
                    (id.clone(), format!("done-{}", task.key)),
                    task.done,
                    window,
                    cx,
                )
            })
            .collect();
        let theme = cx.theme();
        let duration = motion::duration(motion::BASE, cx);
        let rows = self
            .tasks
            .into_iter()
            .zip(turns)
            .enumerate()
            .map(|(ix, (task, turn))| {
                let (icon, ink) = match task.done {
                    true => (IconName::CircleCheck, theme.colors.success),
                    false => (IconName::Circle, theme.colors.fg_subtle),
                };
                let mark = div()
                    .flex_none()
                    .pt_0p5()
                    .child(Icon::new(icon).size(IconSize::Sm).color(ink))
                    .with_animation(
                        (id.clone(), format!("mark-{}-{turn}", task.key)),
                        Animation::new(duration).with_easing(motion::ease_out_cubic),
                        move |mark, t| match turn {
                            0 => mark,
                            _ => mark.opacity(t),
                        },
                    );
                let start = (!task.done).then(|| {
                    let (key, start) = (task.key.clone(), on_start.clone());
                    Button::new(
                        (id.clone(), format!("start-{}", task.key)),
                        start_label.clone(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(move |_, window, cx| {
                        crate::info!("setup checklist: start task {}", ix);
                        start(&key, window, cx)
                    })
                });
                let key = task.key.clone();
                div()
                    .debug_selector(move || format!("setup-task-{key}"))
                    .flex()
                    .items_start()
                    .gap_3()
                    .py_2p5()
                    .when(ix > 0, |row| {
                        row.border_t_1().border_color(theme.colors.border)
                    })
                    .child(mark)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .when(task.done, |title| {
                                        title.line_through().text_color(theme.colors.fg_muted)
                                    })
                                    .child(task.title),
                            )
                            .child(
                                div()
                                    .text_size(theme.text_size(TextSize::Sm))
                                    .text_color(theme.colors.fg_muted)
                                    .child(task.body),
                            ),
                    )
                    .children(start.map(|start| div().flex_none().child(start)))
            });
        let finished = (done == all).then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .pt_2()
                .child(
                    div()
                        .text_size(theme.text_size(TextSize::Sm))
                        .text_color(theme.colors.success)
                        .child(finished_label),
                )
                .children(self.on_dismiss.map(|run| {
                    Button::new((id.clone(), "hide"), hide_label)
                        .size(ControlSize::Sm)
                        .on_click(move |_, window, cx| {
                            crate::info!("setup checklist: hidden");
                            run(window, cx)
                        })
                }))
        });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w(theme.label_width())
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title),
                    )
                    .child(
                        tabular(div())
                            .debug_selector({
                                let tally = tally.clone();
                                move || format!("setup-{tally}")
                            })
                            .flex_none()
                            .text_size(theme.text_size(TextSize::Sm))
                            .text_color(theme.colors.fg_muted)
                            .child(tally),
                    ),
            )
            .child(
                ProgressBar::new((id.clone(), "progress"), done as f32 / all as f32).segments(all),
            )
            .child(div().flex().flex_col().children(rows))
            .children(finished)
    }
}
