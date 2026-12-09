use std::{ops::Range, rc::Rc};

use alacritty_terminal::vte::ansi::CursorShape;
use gpui::{
    BorderStyle, Bounds, ElementInputHandler, Entity, Font, FontStyle, FontWeight, Hsla,
    IntoElement, Pixels, Size, StrikethroughStyle, Styled, TextAlign, TextRun, UnderlineStyle,
    canvas, fill, outline, point, size,
};

use super::{
    frame::{Frame, Lit, Style},
    links::Target,
    view::Terminal,
};
use crate::primitives::caret_bar;

/// How a terminal paints: font and cell, ink, and the colors of what it marks.
pub(crate) struct Look {
    pub font: Font,
    pub size: Pixels,
    pub cell: Size<Pixels>,
    pub focused: bool,
    pub caret: Hsla,
    pub caret_width: Pixels,
    pub rule: Pixels,
    pub selection: Hsla,
    pub found: Hsla,
    pub current: Hsla,
    pub link: Hsla,
}

/// The face a style prints in.
fn font(style: &Style, base: &Font) -> Font {
    Font {
        weight: if style.bold {
            FontWeight((base.weight.0 + 300.0).min(FontWeight::BLACK.0))
        } else {
            base.weight
        },
        style: if style.italic {
            FontStyle::Italic
        } else {
            base.style
        },
        ..base.clone()
    }
}

/// The grid, fitted to its box: it tells the terminal its size and origin, then paints each row.
pub(crate) fn grid(
    terminal: Entity<Terminal>,
    frame: Rc<Frame>,
    hovered: Option<(usize, Range<usize>, Target)>,
    look: Look,
) -> impl IntoElement {
    let (fit, typing) = (terminal.clone(), terminal);
    let cell = look.cell;
    canvas(
        move |bounds, window, cx| {
            let columns = (bounds.size.width / cell.width).floor() as usize;
            let lines = (bounds.size.height / cell.height).floor() as usize;
            fit.update(cx, |terminal, cx| {
                terminal.origin = bounds.origin;
                let before = terminal.size;
                terminal.resize(columns, lines);
                if terminal.size != before {
                    cx.notify();
                    window.request_animation_frame();
                }
            });
        },
        move |bounds, _, window, cx| {
            let focus = typing.read(cx).focus.clone();
            window.handle_input(&focus, ElementInputHandler::new(bounds, typing.clone()), cx);
            let at = |row: usize, column: usize| {
                bounds.origin + point(cell.width * column as f32, cell.height * row as f32)
            };
            for (ix, row) in frame.rows.iter().enumerate() {
                let runs: Vec<TextRun> = row
                    .runs
                    .iter()
                    .map(|(len, style)| TextRun {
                        len: *len,
                        font: font(style, &look.font),
                        color: style.fg,
                        background_color: style.bg,
                        underline: style.underline.then_some(UnderlineStyle {
                            thickness: look.rule,
                            color: Some(style.fg),
                            wavy: false,
                        }),
                        strikethrough: style.strike.then_some(StrikethroughStyle {
                            thickness: look.rule,
                            color: Some(style.fg),
                        }),
                    })
                    .collect();
                let shaped = window.text_system().shape_line(
                    row.text.clone().into(),
                    look.size,
                    &runs,
                    Some(cell.width),
                );
                let ground = shaped.paint_background(
                    at(ix, 0),
                    cell.height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                if let Err(error) = ground {
                    log::error!("terminal: row {ix}'s ground failed to paint: {error:#}");
                }
                for (_, columns, why) in frame.lit.iter().filter(|(row, ..)| *row == ix) {
                    let wash = match why {
                        Lit::Selected => look.selection,
                        Lit::Found => look.found,
                        Lit::Current => look.current,
                    };
                    let extent = size(cell.width * columns.len() as f32, cell.height);
                    window.paint_quad(fill(Bounds::new(at(ix, columns.start), extent), wash));
                }
                if let Err(error) =
                    shaped.paint(at(ix, 0), cell.height, TextAlign::Left, None, window, cx)
                {
                    log::error!("terminal: row {ix} failed to paint: {error:#}");
                }
                for (column, cluster, style) in &row.clusters {
                    let run = TextRun {
                        len: cluster.len(),
                        font: font(style, &look.font),
                        color: style.fg,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let painted = window
                        .text_system()
                        .shape_line(cluster.clone().into(), look.size, &[run], None)
                        .paint(
                            at(ix, *column),
                            cell.height,
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    if let Err(error) = painted {
                        log::error!("terminal: a cluster in row {ix} failed to paint: {error:#}");
                    }
                }
            }
            if let Some((row, columns, _)) = &hovered {
                let under = at(*row, columns.start) + point(Pixels::ZERO, cell.height - look.rule);
                let extent = size(cell.width * columns.len() as f32, look.rule);
                window.paint_quad(fill(Bounds::new(under, extent), look.link));
            }
            if let Some((row, column, shape)) = frame.cursor {
                let origin = at(row, column);
                let quad = match (shape, look.focused) {
                    (CursorShape::HollowBlock, _) | (_, false) => {
                        outline(Bounds::new(origin, cell), look.caret, BorderStyle::Solid)
                    }
                    (CursorShape::Beam, true) => {
                        let scale = window.scale_factor();
                        let bar = caret_bar(origin, look.caret_width, cell.height, scale);
                        fill(bar, look.caret)
                    }
                    (CursorShape::Underline, true) => fill(
                        Bounds::new(
                            origin + point(Pixels::ZERO, cell.height - look.caret_width),
                            size(cell.width, look.caret_width),
                        ),
                        look.caret,
                    ),
                    (CursorShape::Block | CursorShape::Hidden, true) => {
                        fill(Bounds::new(origin, cell), look.caret.opacity(0.45))
                    }
                };
                window.paint_quad(quad);
            }
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(bold: bool, italic: bool) -> Style {
        Style {
            fg: gpui::black(),
            bg: None,
            bold,
            italic,
            underline: false,
            strike: false,
        }
    }

    fn base(weight: f32, style: FontStyle) -> Font {
        Font {
            weight: FontWeight(weight),
            style,
            ..Font::default()
        }
    }

    #[test]
    fn bold_prints_heavier_than_the_base_font() {
        let run = font(&style(true, false), &base(300.0, FontStyle::Normal));
        assert_eq!(run.weight, FontWeight(600.0), "300 bolds as 600, not 700");
        let run = font(&style(true, false), &base(400.0, FontStyle::Normal));
        assert_eq!(run.weight, FontWeight::BOLD, "400 bolds as 700, as before");
    }

    #[test]
    fn bold_stops_at_black() {
        let run = font(&style(true, false), &base(800.0, FontStyle::Normal));
        assert_eq!(run.weight, FontWeight::BLACK);
        let run = font(&style(true, false), &base(900.0, FontStyle::Normal));
        assert_eq!(run.weight, FontWeight::BLACK);
    }

    #[test]
    fn a_run_that_is_not_italic_keeps_the_base_style() {
        let run = font(&style(false, false), &base(300.0, FontStyle::Italic));
        assert_eq!(run.style, FontStyle::Italic, "the base face stays italic");
        assert_eq!(run.weight, FontWeight(300.0), "and keeps its weight");
        let run = font(&style(false, true), &base(300.0, FontStyle::Normal));
        assert_eq!(
            run.style,
            FontStyle::Italic,
            "an italic run asks for italic"
        );
    }
}
