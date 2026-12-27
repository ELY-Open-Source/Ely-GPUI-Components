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

/// The accessible name of a blame's populated parts, the date as its cell shows it; the commit when none has text.
pub(super) fn blame_label(
    blame: &Blame,
    time: BlameTime,
    cell: &BlameCellMetrics,
    cx: &App,
) -> SharedString {
    let said = [
        blame.author.clone(),
        date_text(blame, time, cell.now, cx),
        blame.subject.clone(),
    ]
    .iter()
    .map(|part| one_line(part).trim().to_string())
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(", ");
    match said.is_empty() {
        true => one_line(&blame.commit).trim().to_string().into(),
        false => said.into(),
    }
}

/// A part as one shaped line: control characters, line breaks among them, become spaces.
fn one_line(text: &str) -> SharedString {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .into()
}

#[derive(Clone)]
pub(super) struct BlameCellMetrics {
    advance: Pixels,
    avatar: Pixels,
    text_size: Pixels,
    now: Timestamp,
    family: SharedString,
}

impl BlameCellMetrics {
    pub(super) fn new(advance: Pixels, rem_size: Pixels, family: &SharedString, cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            advance,
            avatar: theme.avatar_size(AvatarSize::Xs).to_pixels(rem_size),
            text_size: theme.text_size(TextSize::Xs).to_pixels(rem_size),
            now: format::now(),
            family: family.clone(),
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
        cell: &BlameCellMetrics,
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

fn text_width(text: &str, weight: FontWeight, cell: &BlameCellMetrics, window: &Window) -> Pixels {
    if text.is_empty() {
        return Pixels::ZERO;
    }
    let text = one_line(text);
    let mut face = font(cell.family.clone());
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
        .shape_line(text, cell.text_size, &[run], None)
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
                    crate::error!(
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
    cell: &BlameCellMetrics,
    window: &Window,
    cx: &App,
) -> Pixels {
    match column {
        BlameColumn::Author => {
            let name = || {
                capped(
                    text_width(&blame.author, FontWeight::MEDIUM, cell, window),
                    layout.author_width,
                    cell,
                )
            };
            match layout.author {
                BlameAuthor::Name => name(),
                BlameAuthor::Avatar => cell.avatar,
                BlameAuthor::AvatarAndName => cell.avatar + cell.advance + name(),
            }
        }
        BlameColumn::Date => text_width(
            &date_text(blame, layout.time, cell.now, cx),
            FontWeight::NORMAL,
            cell,
            window,
        ),
        BlameColumn::Subject => capped(
            text_width(&blame.subject, FontWeight::NORMAL, cell, window),
            layout.subject_width,
            cell,
        ),
    }
}

/// A text's width held to a column's cap in character cells.
fn capped(width: Pixels, cap: BlameWidth, cell: &BlameCellMetrics) -> Pixels {
    match cap {
        BlameWidth::Full => width,
        BlameWidth::Max(0) => Pixels::ZERO,
        BlameWidth::Max(cells) => width.min(cell.advance * (cells as f32 + 0.05)),
    }
}

pub(super) struct BlameCells<'a> {
    id: &'a ElementId,
    line: usize,
    layout: &'a BlameLayout,
    metrics: &'a BlameMetrics,
    cell: &'a BlameCellMetrics,
    window: &'a Window,
    cx: &'a App,
}

impl<'a> BlameCells<'a> {
    pub(super) fn new(
        id: &'a ElementId,
        line: usize,
        layout: &'a BlameLayout,
        metrics: &'a BlameMetrics,
        cell: &'a BlameCellMetrics,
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
        // Names and subjects give way in a gutter held narrower than its columns; dates stay whole.
        let cell = match column {
            BlameColumn::Author | BlameColumn::Subject => cell.flex_shrink_1().min_w_0(),
            BlameColumn::Date => cell,
        };
        match column {
            BlameColumn::Author => match self.layout.author {
                BlameAuthor::Name => cell
                    .whitespace_nowrap()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.fg)
                    .child(Ellipsis::new(one_line(&blame.author)))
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
                            .child(Ellipsis::new(one_line(&blame.author))),
                    )
                    .into_any_element(),
            },
            BlameColumn::Date => cell
                .whitespace_nowrap()
                .text_color(colors.fg_subtle)
                .child(Ellipsis::new(one_line(&date_text(
                    blame,
                    self.layout.time,
                    self.cell.now,
                    self.cx,
                ))))
                .into_any_element(),
            BlameColumn::Subject => cell
                .whitespace_nowrap()
                .text_color(colors.fg_muted)
                .child(Ellipsis::new(one_line(&blame.subject)))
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

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, px};

    use super::{BlameCellMetrics, blame_label, one_line};
    use crate::{
        Blame, BlameTime,
        theme::{ActiveTheme, Theme},
    };

    #[test]
    fn line_breaks_and_controls_become_spaces() {
        assert_eq!(
            one_line("first\nsecond\r\tthird").as_ref(),
            "first second  third"
        );
        assert_eq!(one_line("plain").as_ref(), "plain");
    }

    #[gpui::test]
    fn a_blame_with_only_a_date_names_its_button_by_the_date(cx: &mut TestAppContext) {
        cx.update(Theme::init);
        let blame = Blame {
            commit: "a1".into(),
            author: "".into(),
            when: "".into(),
            subject: "".into(),
            age: 0.0,
            avatar: None,
            timestamp: Some(jiff::Timestamp::from_second(1_700_000_000).expect("in range")),
            offset_minutes: 0,
        };
        let said = cx.update(|cx| {
            let family = cx.theme().font_family.clone();
            let cell = BlameCellMetrics::new(px(8.0), px(16.0), &family, cx);
            blame_label(&blame, BlameTime::Absolute, &cell, cx)
        });
        assert_eq!(said.as_ref(), "2023-11-14");
    }

    #[gpui::test]
    fn a_blame_with_no_text_names_its_button_by_the_commit(cx: &mut TestAppContext) {
        cx.update(Theme::init);
        let blame = Blame {
            commit: "a1b2c3".into(),
            author: " ".into(),
            when: "".into(),
            subject: "\n".into(),
            age: 0.0,
            avatar: None,
            timestamp: None,
            offset_minutes: 0,
        };
        let said = cx.update(|cx| {
            let family = cx.theme().font_family.clone();
            let cell = BlameCellMetrics::new(px(8.0), px(16.0), &family, cx);
            blame_label(&blame, BlameTime::Absolute, &cell, cx)
        });
        assert_eq!(said.as_ref(), "a1b2c3");
    }
}
