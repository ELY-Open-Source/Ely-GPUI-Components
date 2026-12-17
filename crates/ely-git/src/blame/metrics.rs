use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Pixels, SharedString,
    Styled, TextRun, Window, div, font, prelude::*,
};
use jiff::{
    Timestamp,
    tz::{Offset, TimeZone},
};

use crate::{
    data_display::Avatar,
    theme::{ActiveTheme, AvatarSize, TextSize},
    typography::{Ellipsis, format},
};

use super::{Blame, BlameAlignment, BlameAuthor, BlameColumn, BlameLayout, BlameTime, BlameWidth};

/// The accessible name of a blame's populated parts.
pub(super) fn blame_label(blame: &Blame) -> SharedString {
    [&blame.author, &blame.when, &blame.subject]
        .into_iter()
        .filter(|part| !part.is_empty())
        .map(|part| part.as_ref())
        .collect::<Vec<&str>>()
        .join(", ")
        .into()
}

#[derive(Clone, Copy)]
pub(super) struct BlameCellMetrics {
    advance: Pixels,
    avatar: Pixels,
    text_size: Pixels,
    now: Timestamp,
}

impl BlameCellMetrics {
    pub(super) fn new(advance: Pixels, rem_size: Pixels, cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            advance,
            avatar: theme.avatar_size(AvatarSize::Xs).to_pixels(rem_size),
            text_size: theme.text_size(TextSize::Xs).to_pixels(rem_size),
            now: format::now(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BlameMetrics {
    widths: [Pixels; 3],
    pub(super) total: Pixels,
}

impl BlameMetrics {
    pub(super) fn measure(
        layout: &BlameLayout,
        owners: &[Option<usize>],
        blames: &[Blame],
        cell: BlameCellMetrics,
        window: &Window,
        cx: &App,
    ) -> Self {
        let mut metrics = Self::default();
        if layout.columns.is_empty() {
            return metrics;
        }
        let mut seen = vec![false; blames.len()];
        let mut natural = Pixels::ZERO;
        for owner in owners.iter().flatten() {
            let Some(blame) = blames.get(*owner) else {
                continue;
            };
            if seen.get(*owner).copied().unwrap_or(false) {
                continue;
            }
            if let Some(slot) = seen.get_mut(*owner) {
                *slot = true;
            }
            let mut row = Pixels::ZERO;
            let mut shown = 0usize;
            for &column in &layout.columns {
                let width = column_width(blame, column, layout, cell, window, cx);
                metrics.widths[column.index()] = metrics.widths[column.index()].max(width);
                if width > Pixels::ZERO {
                    row += width;
                    shown += 1;
                }
            }
            if shown > 1 {
                row += cell.advance * (shown - 1) as f32;
            }
            natural = natural.max(row);
        }
        metrics.total = match layout.alignment {
            BlameAlignment::Columns => {
                let mut total = Pixels::ZERO;
                let mut shown = 0usize;
                for &column in &layout.columns {
                    let width = metrics.widths[column.index()];
                    if width > Pixels::ZERO {
                        total += width;
                        shown += 1;
                    }
                }
                if shown > 1 {
                    total += cell.advance * (shown - 1) as f32;
                }
                total
            }
            BlameAlignment::Natural => natural,
        };
        metrics
    }
}

pub(super) fn valid_offset(offset_minutes: i32) -> bool {
    fixed_zone(offset_minutes).is_some()
}

fn fixed_zone(offset_minutes: i32) -> Option<TimeZone> {
    offset_minutes
        .checked_mul(60)
        .and_then(|seconds| Offset::from_seconds(seconds).ok())
        .map(TimeZone::fixed)
}

fn text_width(
    text: &str,
    weight: FontWeight,
    cell: BlameCellMetrics,
    window: &Window,
    cx: &App,
) -> Pixels {
    if text.is_empty() {
        return Pixels::ZERO;
    }
    let mut face = font(cx.theme().font_family.clone());
    face.weight = weight;
    let run = TextRun {
        len: text.len(),
        font: face,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_string()),
            cell.text_size,
            &[run],
            None,
        )
        .width
        + cell.advance * 0.1
}

fn date_text(blame: &Blame, time: BlameTime, now: Timestamp, cx: &App) -> SharedString {
    let Some(at) = blame.timestamp else {
        return blame.when.clone();
    };
    match time {
        BlameTime::Relative => crate::typography::relative_text(cx, at, now),
        BlameTime::Absolute => {
            let zone = fixed_zone(blame.offset_minutes).unwrap_or(TimeZone::UTC);
            match format::datetime(at, &zone, "%Y-%m-%d") {
                Ok(text) => text.into(),
                Err(_) => {
                    log::error!(
                        "blame view: blame date outside the calendar; shown as a timestamp"
                    );
                    at.to_string().into()
                }
            }
        }
    }
}

fn column_width(
    blame: &Blame,
    column: BlameColumn,
    layout: &BlameLayout,
    cell: BlameCellMetrics,
    window: &Window,
    cx: &App,
) -> Pixels {
    match column {
        BlameColumn::Author => match layout.author {
            BlameAuthor::Name => text_width(&blame.author, FontWeight::MEDIUM, cell, window, cx),
            BlameAuthor::Avatar => cell.avatar,
            BlameAuthor::AvatarAndName => {
                cell.avatar
                    + cell.advance
                    + text_width(&blame.author, FontWeight::MEDIUM, cell, window, cx)
            }
        },
        BlameColumn::Date => text_width(
            &date_text(blame, layout.time, cell.now, cx),
            FontWeight::NORMAL,
            cell,
            window,
            cx,
        ),
        BlameColumn::Subject => {
            let width = text_width(&blame.subject, FontWeight::NORMAL, cell, window, cx);
            match layout.subject_width {
                BlameWidth::Full => width,
                BlameWidth::Max(0) => Pixels::ZERO,
                BlameWidth::Max(cells) => width.min(cell.advance * (cells as f32 + 0.05)),
            }
        }
    }
}

pub(super) struct BlameCells<'a> {
    id: &'a ElementId,
    line: usize,
    layout: &'a BlameLayout,
    metrics: &'a BlameMetrics,
    cell: BlameCellMetrics,
    window: &'a Window,
    cx: &'a App,
}

impl<'a> BlameCells<'a> {
    pub(super) fn new(
        id: &'a ElementId,
        line: usize,
        layout: &'a BlameLayout,
        metrics: &'a BlameMetrics,
        cell: BlameCellMetrics,
        window: &'a Window,
        cx: &'a App,
    ) -> Self {
        Self {
            id,
            line,
            layout,
            metrics,
            cell,
            window,
            cx,
        }
    }

    pub(super) fn render(self, blame: &Blame) -> Vec<AnyElement> {
        let mut children = Vec::new();
        if self.layout.columns.is_empty() {
            return children;
        }
        let aligned = self.layout.alignment == BlameAlignment::Columns;
        let mut shown = false;
        for &column in &self.layout.columns {
            let width = if aligned {
                self.metrics.widths[column.index()]
            } else {
                column_width(blame, column, self.layout, self.cell, self.window, self.cx)
            };
            if width <= Pixels::ZERO {
                continue;
            }
            if shown {
                children.push(div().flex_none().w(self.cell.advance).into_any_element());
            }
            shown = true;
            children.push(self.column(blame, column, width));
        }
        children
    }

    fn column(&self, blame: &Blame, column: BlameColumn, width: Pixels) -> AnyElement {
        let colors = self.cx.theme().colors.clone();
        let line = self.line;
        let name = match column {
            BlameColumn::Author => "author",
            BlameColumn::Date => "date",
            BlameColumn::Subject => "subject",
        };
        let cell = div()
            .debug_selector(move || format!("blame-view-{name}-{line}"))
            .flex_none()
            .w(width)
            .h_full()
            .flex()
            .items_center()
            .overflow_hidden();
        match column {
            BlameColumn::Author => match self.layout.author {
                BlameAuthor::Name => cell
                    .whitespace_nowrap()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.fg)
                    .child(Ellipsis::new(blame.author.clone()))
                    .into_any_element(),
                BlameAuthor::Avatar => cell.child(self.avatar(blame)).into_any_element(),
                BlameAuthor::AvatarAndName => cell
                    .child(self.avatar(blame))
                    .child(div().flex_none().w(self.cell.advance))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(colors.fg)
                            .child(Ellipsis::new(blame.author.clone())),
                    )
                    .into_any_element(),
            },
            BlameColumn::Date => cell
                .whitespace_nowrap()
                .text_color(colors.fg_subtle)
                .child(Ellipsis::new(date_text(
                    blame,
                    self.layout.time,
                    self.cell.now,
                    self.cx,
                )))
                .into_any_element(),
            BlameColumn::Subject => cell
                .whitespace_nowrap()
                .text_color(colors.fg_muted)
                .child(Ellipsis::new(blame.subject.clone()))
                .into_any_element(),
        }
    }

    fn avatar(&self, blame: &Blame) -> Avatar {
        let avatar = Avatar::new(
            (self.id.clone(), format!("author-{}", self.line)),
            blame.author.clone(),
        )
        .size(AvatarSize::Xs);
        match &blame.avatar {
            Some(source) => avatar.image(source.clone()),
            None => avatar,
        }
    }
}
