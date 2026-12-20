use super::*;

/// A folded stretch's size, as the viewer says it.
pub(super) fn unchanged(cx: &App, count: usize) -> SharedString {
    i18n::text(
        cx,
        if count == 1 {
            "git.diff.unchanged.one"
        } else {
            "git.diff.unchanged.other"
        },
        &[("n", &count.to_string())],
    )
}

pub(super) struct ScrollLayout {
    pub(super) max_x: [Pixels; 3],
    pub(super) viewport: [Pixels; 3],
    pub(super) text_left: [Pixels; 3],
}

struct MeasuredDiff {
    stretches: Rc<Vec<Stretch>>,
    family: SharedString,
    size: Pixels,
    weight: Option<FontWeight>,
    line_height: f32,
    syntax: Option<&'static Syntax>,
    layout: DiffLayout,
    open: Vec<usize>,
    closable: bool,
    notes: bool,
    folds: bool,
    headers: bool,
    code_folds: bool,
    folded_code: Vec<(DiffSide, usize)>,
    code: [Pixels; 3],
}

pub(super) struct Metrics {
    pub font_size: Pixels,
    pub leading: f32,
    pub weight: FontWeight,
    pub number_width: Pixels,
    pub fold_width: Pixels,
    pub divider_width: Pixels,
    pub split: bool,
    pub split_ratio: f32,
    pub viewport_width: Pixels,
    pub track: Pixels,
    pub left_track: Pixels,
    pub gutter_strip: bool,
    pub adaptive: bool,
    pub advance: Pixels,
    pub old_blame_width: Pixels,
    pub new_blame_width: Pixels,
    pub unified_blame_width: Pixels,
    pub folds: bool,
    pub gap: Pixels,
}

fn text_width(
    text: impl IntoElement,
    family: SharedString,
    font_size: Pixels,
    weight: FontWeight,
    window: &mut Window,
    cx: &mut App,
) -> Pixels {
    div()
        .font_family(family)
        .text_size(font_size)
        .font_weight(weight)
        .whitespace_nowrap()
        .child(text)
        .into_any_element()
        .layout_as_root(
            gpui::size(
                gpui::AvailableSpace::MaxContent,
                gpui::AvailableSpace::MaxContent,
            ),
            window,
            cx,
        )
        .width
}

fn measure_line(
    line: &DiffLine,
    colors: &crate::theme::Palette,
    syntax: Option<&Syntax>,
    family: &SharedString,
    metrics: &Metrics,
    window: &mut Window,
    cx: &mut App,
) -> Pixels {
    let text = code(line, colors, syntax, Range::default(), (&[], None), cx);
    text_width(
        div().whitespace_nowrap().child(text),
        family.clone(),
        metrics.font_size,
        metrics.weight,
        window,
        cx,
    )
}

pub(super) fn scroll_layout(
    viewer: &DiffViewer,
    rows: &[Shown],
    colors: &crate::theme::Palette,
    family: &SharedString,
    metrics: Metrics,
    window: &mut Window,
    cx: &mut App,
) -> ScrollLayout {
    let measure_state = window.use_keyed_state((viewer.id.clone(), "measure"), cx, |_, _| {
        None::<MeasuredDiff>
    });
    let cached = {
        let state = measure_state.read(cx);
        state
            .as_ref()
            .filter(|measured| {
                Rc::ptr_eq(&measured.stretches, &viewer.stretches)
                    && measured.family == *family
                    && measured.size == metrics.font_size
                    && measured.weight == viewer.font_weight
                    && measured.line_height == metrics.leading
                    && measured.syntax.map(|syntax| syntax as *const Syntax)
                        == viewer.syntax.map(|syntax| syntax as *const Syntax)
                    && measured.layout == viewer.layout
                    && measured.open == viewer.open
                    && measured.closable == viewer.on_close.is_some()
                    && measured.notes == viewer.no_newline_note
                    && measured.folds == viewer.fold_controls
                    && measured.headers == viewer.hunk_headers
                    && measured.code_folds == viewer.code_folds
                    && measured.folded_code == viewer.folded_code
            })
            .map(|measured| measured.code)
    };
    let code_width = match cached {
        Some(code) => code,
        None => {
            let mut code_width = [Pixels::ZERO; 3];
            for row in rows.iter() {
                match row {
                    Shown::Line(_, line) => {
                        code_width[0] = code_width[0].max(measure_line(
                            line,
                            colors,
                            viewer.syntax,
                            family,
                            &metrics,
                            window,
                            cx,
                        ));
                    }
                    Shown::Pair(left, right) => {
                        if let Some((_, line)) = left {
                            code_width[1] = code_width[1].max(measure_line(
                                line,
                                colors,
                                viewer.syntax,
                                family,
                                &metrics,
                                window,
                                cx,
                            ));
                        }
                        if let Some((_, line)) = right {
                            code_width[2] = code_width[2].max(measure_line(
                                line,
                                colors,
                                viewer.syntax,
                                family,
                                &metrics,
                                window,
                                cx,
                            ));
                        }
                    }
                    Shown::Header(..) | Shown::Fold(..) | Shown::Note { .. } => {}
                }
            }
            measure_state.update(cx, |state, _| {
                *state = Some(MeasuredDiff {
                    stretches: viewer.stretches.clone(),
                    family: family.clone(),
                    size: metrics.font_size,
                    weight: viewer.font_weight,
                    line_height: metrics.leading,
                    syntax: viewer.syntax,
                    layout: viewer.layout,
                    open: viewer.open.clone(),
                    closable: viewer.on_close.is_some(),
                    notes: viewer.no_newline_note,
                    folds: viewer.fold_controls,
                    headers: viewer.hunk_headers,
                    code_folds: viewer.code_folds,
                    folded_code: viewer.folded_code.clone(),
                    code: code_width,
                });
            });
            code_width
        }
    };
    let sign_width = text_width(
        "−",
        family.clone(),
        metrics.font_size,
        metrics.weight,
        window,
        cx,
    );
    let border = cx.theme().hairline();
    let geometry = gutter::Geometry {
        adaptive: metrics.adaptive,
        gutter_strip: metrics.gutter_strip,
        advance: metrics.advance,
        gap: metrics.gap,
        number_width: metrics.number_width,
        fold_width: metrics.fold_width,
        fold_slot: metrics.folds,
    };
    let unified_gutter = geometry.unified_width(metrics.unified_blame_width);
    let split_old_gutter = geometry.split_width(metrics.old_blame_width);
    let split_new_gutter = geometry.split_width(metrics.new_blame_width);
    let row_left = if metrics.track > Pixels::ZERO {
        if metrics.gutter_strip {
            Pixels::ZERO
        } else {
            metrics.gap
        }
    } else {
        metrics.gap
    };
    let unified_left = border
        + row_left
        + unified_gutter
        + if metrics.gutter_strip {
            Pixels::ZERO
        } else {
            metrics.gap
        }
        + sign_width
        + if metrics.gutter_strip {
            metrics.gap
        } else {
            Pixels::ZERO
        }
        + if metrics.gutter_strip {
            Pixels::ZERO
        } else {
            metrics.gap
        };
    let side_gap = if metrics.gutter_strip {
        Pixels::ZERO
    } else {
        metrics.gap
    };
    let split_old_left = split_old_gutter + side_gap;
    let split_new_left = split_new_gutter + side_gap;
    let mut layout = ScrollLayout {
        max_x: [Pixels::ZERO; 3],
        viewport: [Pixels::ZERO; 3],
        text_left: [unified_left, split_old_left, split_new_left],
    };
    if metrics.split {
        let available = (metrics.viewport_width - metrics.divider_width).max(Pixels::ZERO);
        let left_total = available * metrics.split_ratio;
        let right_total = available * (1.0 - metrics.split_ratio);
        layout.viewport[1] = (left_total - metrics.left_track - split_old_left).max(Pixels::ZERO);
        layout.viewport[2] = (right_total - metrics.track - split_new_left).max(Pixels::ZERO);
        layout.max_x[1] = (code_width[1] - layout.viewport[1]).max(Pixels::ZERO);
        layout.max_x[2] = (code_width[2] - layout.viewport[2]).max(Pixels::ZERO);
    } else {
        let right = if metrics.track > Pixels::ZERO {
            metrics.track
        } else {
            metrics.gap
        };
        layout.viewport[0] =
            (metrics.viewport_width - border - right - unified_left).max(Pixels::ZERO);
        layout.max_x[0] = (code_width[0] - layout.viewport[0]).max(Pixels::ZERO);
    }
    layout
}
