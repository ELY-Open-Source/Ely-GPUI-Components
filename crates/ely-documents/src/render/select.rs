//! Read-only text the pointer selects across blocks.

use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    App, ClipboardItem, CursorStyle, Div, Entity, FocusHandle, HighlightStyle, InteractiveElement,
    MouseButton, Pixels, Point, Styled, TextLayout, Window, point,
};

use crate::theme::ActiveTheme;

/// What a right press on selectable text found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RightPress {
    /// The selected text, if any.
    pub selected: Option<String>,
    /// The address of the link pressed.
    pub link: Option<String>,
    /// The address of the picture pressed.
    pub image: Option<String>,
    /// Where the press fell, in window pixels.
    pub position: Point<Pixels>,
}

/// Takes a right press on selectable text.
pub(crate) type OnMenu = Rc<dyn Fn(RightPress, &mut Window, &mut App)>;

/// A byte of one drawn text, texts counted in drawing order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Spot {
    text: usize,
    at: usize,
}

/// One drawn text, as the last frame laid it out.
#[derive(Clone)]
pub(crate) struct Drawn {
    /// A list item's marker, copied before its first text.
    lead: String,
    text: String,
    /// The text as laid out; a seat an element has yet to fill has none.
    layout: Option<TextLayout>,
    links: Vec<(Range<usize>, String)>,
    /// Set on a code block's seat.
    seat: Option<Seated>,
}

/// A code block's seat: its source, the text it held last frame, and how far
/// its element got this frame.
#[derive(Clone)]
struct Seated {
    source: String,
    before: String,
    stage: Stage,
}

/// A seat fills once and lays once per frame, in this order.
#[derive(Clone)]
enum Stage {
    Empty,
    /// Filled, its layout kept until its element is prepainted.
    Filled(TextLayout),
    Laid,
}

/// A body's selection, kept across frames.
pub(crate) struct Selection {
    focus: FocusHandle,
    anchor: Spot,
    head: Spot,
    dragging: bool,
    texts: Vec<Drawn>,
    /// The frame whose texts these are.
    frame: u64,
    /// The span went while a frame drew, so what it drew shows the old one.
    redraw: bool,
}

impl Selection {
    pub(crate) fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            anchor: Spot::default(),
            head: Spot::default(),
            dragging: false,
            texts: Vec::new(),
            frame: 0,
            redraw: false,
        }
    }

    fn span(&self) -> (Spot, Spot) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }

    /// The selected text, blocks joined by line ends.
    fn selected(&self) -> Option<String> {
        copied(&self.texts, self.span())
    }

    /// Seat `at` of `frame`, if it is this frame's and at `stage`; else refused, logged.
    fn seat_mut(
        &mut self,
        (at, frame): (usize, u64),
        action: &'static str,
        stage: fn(&Stage) -> bool,
    ) -> Option<&mut Drawn> {
        let now = self.frame;
        let drawn = self.texts.get_mut(at).filter(|_| frame == now);
        let ready = drawn
            .as_ref()
            .and_then(|drawn| drawn.seat.as_ref())
            .is_some_and(|seat| stage(&seat.stage));
        if !ready {
            crate::error!(
                "markdown: code {} seat {} of frame {} refused in frame {}",
                action,
                at,
                frame,
                now
            );
            return None;
        }
        drawn
    }

    /// Sets the text drawn at seat `at` of `frame`, an element drawn later
    /// than the body, such as a code block drawn elsewhere; other text than
    /// the seat held last frame drops the selection, as `Gather::finish` does.
    /// The layout counts once its element is prepainted. A seat fills once.
    fn fill(&mut self, at: (usize, u64), text: String, layout: TextLayout) -> bool {
        let empty = |stage: &Stage| matches!(stage, Stage::Empty);
        let Some(Drawn {
            text: drawn,
            seat: Some(seat),
            ..
        }) = self.seat_mut(at, "filled", empty)
        else {
            return false;
        };
        let other = seat.before != text;
        seat.stage = Stage::Filled(layout);
        *drawn = text;
        if other {
            self.drop_span();
        }
        true
    }

    /// Takes seat `at`'s filled layout as laid out, its element prepainted; once.
    fn prepainted(&mut self, at: (usize, u64)) {
        let filled = |stage: &Stage| matches!(stage, Stage::Filled(_));
        let Some(Drawn {
            layout,
            seat: Some(seat),
            ..
        }) = self.seat_mut(at, "prepainted", filled)
        else {
            return;
        };
        if let Stage::Filled(filled) = std::mem::replace(&mut seat.stage, Stage::Laid) {
            *layout = Some(filled);
        }
    }

    /// Lets the selection go while a frame draws; if it held text, the frame's end asks for another.
    fn drop_span(&mut self) {
        self.redraw |= self.anchor != self.head;
        self.anchor = Spot::default();
        self.head = Spot::default();
        self.dragging = false;
    }

    /// The frame's end, every seat filled or left empty: a span that copies
    /// nothing goes, and a span gone while the frame drew asks for one more
    /// frame, so nothing drawn keeps the old wash.
    fn settle(&mut self, window: &Window) {
        if self.anchor != self.head && self.selected().is_none() {
            self.drop_span();
        }
        if std::mem::take(&mut self.redraw) {
            window.request_animation_frame();
        }
    }

    /// The spot under `position`: a text beside it, or one past it.
    fn spot(&self, position: Point<Pixels>) -> Option<Spot> {
        let last = self.texts.len().checked_sub(1)?;
        let mut beside: Option<(Pixels, usize)> = None;
        for (k, drawn) in self.texts.iter().enumerate() {
            // A seat drawn later in the frame has no bounds to read yet.
            let Some(layout) = drawn.layout.as_ref() else {
                continue;
            };
            let bounds = layout.bounds();
            if position.y < bounds.top() {
                if beside.is_none() {
                    return Some(Spot { text: k, at: 0 });
                }
                break;
            }
            if position.y <= bounds.bottom() {
                let gap = (bounds.left() - position.x)
                    .max(position.x - bounds.right())
                    .max(Pixels::ZERO);
                if beside.is_none_or(|(best, _)| gap < best) {
                    beside = Some((gap, k));
                }
            }
        }
        let Some((_, k)) = beside else {
            let at = self.texts[last].text.len();
            return Some(Spot { text: last, at });
        };
        let layout = self.texts[k].layout.as_ref()?;
        let bounds = layout.bounds();
        let across = point(position.x.clamp(bounds.left(), bounds.right()), position.y);
        let (Ok(at) | Err(at)) = layout.index_for_position(across);
        Some(Spot { text: k, at })
    }

    fn link(&self, spot: Spot) -> Option<String> {
        let links = &self.texts.get(spot.text)?.links;
        let (_, url) = links.iter().find(|(range, _)| range.contains(&spot.at))?;
        Some(url.clone())
    }
}

/// `texts` inside the span; a marker leads text taken from its start. None when it would copy nothing.
fn copied(texts: &[Drawn], (from, to): (Spot, Spot)) -> Option<String> {
    if from == to {
        return None;
    }
    let mut parts = Vec::new();
    for (k, drawn) in texts.iter().enumerate().take(to.text + 1).skip(from.text) {
        // A seat its element left unfilled this frame holds no text.
        if drawn.layout.is_none() {
            continue;
        }
        let range = part(k, drawn.text.len(), (from, to));
        let led = range.start == 0 && !range.is_empty();
        let Some(text) = drawn.text.get(range) else {
            crate::error!("markdown: a selection fell inside a character");
            return None;
        };
        parts.push(match led {
            true => format!("{}{text}", drawn.lead),
            false => text.to_owned(),
        });
    }
    let text = parts.join("\n");
    (!text.is_empty()).then_some(text)
}

/// Text `k`'s bytes inside the span.
fn part(k: usize, len: usize, (from, to): (Spot, Spot)) -> Range<usize> {
    let start = if k == from.text { from.at } else { 0 };
    let end = if k == to.text { to.at } else { len };
    start.min(end)..end
}

/// What one frame's drawing reads and gathers.
pub(crate) struct Gather {
    pub(crate) state: Entity<Selection>,
    pub(crate) on_menu: OnMenu,
    span: (Spot, Spot),
    texts: RefCell<Vec<Drawn>>,
    lead: RefCell<String>,
    /// The frame this drawing makes.
    frame: u64,
}

impl Gather {
    pub(crate) fn new(state: Entity<Selection>, on_menu: OnMenu, cx: &App) -> Self {
        let selection = state.read(cx);
        let (span, frame) = (selection.span(), selection.frame.wrapping_add(1));
        Self {
            state,
            on_menu,
            span,
            texts: RefCell::default(),
            lead: RefCell::default(),
            frame,
        }
    }

    /// The selection's highlight on `text`, the next drawn.
    pub(crate) fn over(&self, text: &str, cx: &App) -> Vec<(Range<usize>, HighlightStyle)> {
        let k = self.texts.borrow().len();
        span_over(self.span, k, text, cx)
    }

    /// Reserves a seat for the code `source` drawn later in the frame, such as
    /// a code block drawn elsewhere, and hands it out. The seat holds no text
    /// until its element fills it; a selection keeps it while its source does.
    pub(crate) fn seat(&self, source: &str, cx: &App) -> CodeSelect {
        let at = self.texts.borrow().len();
        let old = self.state.read(cx).texts.get(at);
        let before = old
            .filter(|old| (old.seat.as_ref()).is_some_and(|seat| seat.source == source))
            .map_or(String::new(), |old| old.text.clone());
        self.texts.borrow_mut().push(Drawn {
            lead: self.lead.take(),
            text: String::new(),
            layout: None,
            links: Vec::new(),
            seat: Some(Seated {
                source: source.to_owned(),
                before,
                stage: Stage::Empty,
            }),
        });
        CodeSelect {
            seat: Some(Seat {
                state: self.state.clone(),
                at,
                frame: self.frame,
            }),
        }
    }

    /// Notes a drawn text, in order.
    pub(crate) fn push(&self, text: &str, layout: TextLayout, links: &[(Range<usize>, String)]) {
        self.texts.borrow_mut().push(Drawn {
            lead: self.lead.take(),
            text: text.to_owned(),
            layout: Some(layout),
            links: links.to_vec(),
            seat: None,
        });
    }

    /// Sets the marker the next text copies with; empty drops it.
    pub(crate) fn lead(&self, lead: String) {
        *self.lead.borrow_mut() = lead;
    }

    /// Keeps this frame's texts; other texts drop the selection.
    pub(crate) fn finish(self, cx: &mut App) -> Entity<Selection> {
        let texts = self.texts.into_inner();
        self.state.update(cx, |selection, _| {
            let same = selection.texts.len() == texts.len()
                && (selection.texts.iter().zip(&texts)).all(|(old, new)| alike(old, new));
            if !same {
                selection.drop_span();
            }
            selection.texts = texts;
            selection.frame = self.frame;
        });
        self.state
    }
}

/// Whether two frames drew the same text here: prose by its text, a seat by its source.
fn alike(old: &Drawn, new: &Drawn) -> bool {
    match (&old.seat, &new.seat) {
        (None, None) => old.text == new.text,
        (Some(old), Some(new)) => old.source == new.source,
        _ => false,
    }
}

/// A code block's seat in the body's pointer selection, handed to `code`.
///
/// A block drawn elsewhere joins the drag like prose does: `fill` lays the
/// drawn text in and returns the selection's wash over it, and `prepainted`
/// tells the seat its text has bounds. A block that does not fill, or is not
/// prepainted, as under a hidden parent, leaves its seat empty this frame:
/// the pointer and a copy miss it.
///
/// A seat fills once and lays once per frame; a second fill or prepaint, a
/// prepaint before a fill, or a seat of an earlier frame is refused, logged.
/// A seat no element filled in its frame still takes one late fill until the
/// body draws again; if its text differs, that fill drops the selection once.
#[derive(Clone)]
pub struct CodeSelect {
    seat: Option<Seat>,
}

/// A seat's selection, its place among the frame's texts, and the frame.
#[derive(Clone)]
struct Seat {
    state: Entity<Selection>,
    at: usize,
    frame: u64,
}

impl CodeSelect {
    /// A seat outside any selection, for a body drawn without one.
    pub(crate) fn detached() -> Self {
        Self { seat: None }
    }

    /// Lays `text` and its `layout` in at this seat, as the text is built in
    /// the frame that handed the seat out, and returns the selection's wash
    /// over `text`, to lay under its own colors. Other text than last frame's
    /// drops the selection first. A refused fill washes nothing. The text
    /// joins the pointer and a copy once `prepainted` follows in the same frame.
    pub fn fill(
        &self,
        text: &str,
        layout: TextLayout,
        cx: &mut App,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        let Some(seat) = &self.seat else {
            return Vec::new();
        };
        let filled = seat.state.update(cx, |selection, _| {
            selection.fill((seat.at, seat.frame), text.to_owned(), layout)
        });
        match filled {
            true => span_over(seat.state.read(cx).span(), seat.at, text, cx),
            false => Vec::new(),
        }
    }

    /// Marks the filled text as laid out, from the prepaint of an element
    /// holding it, such as its `on_children_prepainted`; before this the
    /// pointer and a copy miss it. Called anywhere else, the layout has no
    /// bounds yet and a press on the body panics inside gpui's `TextLayout`.
    pub fn prepainted(&self, cx: &mut App) {
        let Some(seat) = &self.seat else {
            return;
        };
        let at = (seat.at, seat.frame);
        seat.state
            .update(cx, |selection, _| selection.prepainted(at));
    }
}

/// The selection's highlight over `text` at seat `at`, bytes inside the span.
fn span_over(
    span: (Spot, Spot),
    at: usize,
    text: &str,
    cx: &App,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let (from, to) = span;
    let range = part(at, text.len(), span);
    if from == to || at < from.text || at > to.text || range.is_empty() {
        return Vec::new();
    }
    // Last frame's span may not fit new text.
    let fits = range.end <= text.len()
        && text.is_char_boundary(range.start)
        && text.is_char_boundary(range.end);
    if !fits {
        return Vec::new();
    }
    let style = HighlightStyle {
        background_color: Some(cx.theme().colors.selection),
        ..Default::default()
    };
    vec![(range, style)]
}

/// A right press on a picture, its selection kept.
pub(crate) fn picture_press(
    state: &Entity<Selection>,
    on_menu: &OnMenu,
    (image, link): (String, Option<String>),
    position: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let selected = state.read(cx).selected();
    let press = RightPress {
        selected,
        link,
        image: Some(image),
        position,
    };
    on_menu(press, window, cx);
}

/// `body` selects by drag, copies on the secondary C and selects all on A.
pub(crate) fn selectable(body: Div, state: Entity<Selection>, on_menu: OnMenu, cx: &App) -> Div {
    let focus = state.read(cx).focus.clone();
    let (down, moved, up, out, right) = (
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
    );
    let settle = state.clone();
    body.track_focus(&focus)
        .on_children_prepainted(move |_, window, cx| {
            settle.update(cx, |selection, _| selection.settle(window));
        })
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            down.update(cx, |selection, cx| {
                window.focus(&selection.focus, cx);
                let Some(spot) = selection.spot(event.position) else {
                    return;
                };
                if !event.modifiers.shift {
                    selection.anchor = spot;
                }
                selection.head = spot;
                selection.dragging = true;
                cx.notify();
            })
        })
        .on_mouse_move(move |event, _, cx| {
            moved.update(cx, |selection, cx| {
                if !selection.dragging || !event.dragging() {
                    return;
                }
                if let Some(spot) = selection.spot(event.position)
                    && spot != selection.head
                {
                    selection.head = spot;
                    cx.notify();
                }
            })
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            up.update(cx, |selection, _| selection.dragging = false)
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
            out.update(cx, |selection, _| selection.dragging = false)
        })
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            let selection = right.read(cx);
            let link = selection
                .spot(event.position)
                .and_then(|spot| selection.link(spot));
            let press = RightPress {
                selected: selection.selected(),
                link,
                image: None,
                position: event.position,
            };
            on_menu(press, window, cx);
        })
        .on_key_down(move |event, _, cx| {
            if !event.keystroke.modifiers.secondary(cx) {
                return;
            }
            match event.keystroke.key.as_str() {
                "c" => {
                    let Some(text) = state.read(cx).selected() else {
                        return;
                    };
                    crate::info!("markdown: a selection copied");
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    cx.stop_propagation();
                }
                "a" => {
                    state.update(cx, |selection, cx| {
                        let Some(last) = selection.texts.last() else {
                            return;
                        };
                        selection.anchor = Spot::default();
                        selection.head = Spot {
                            text: selection.texts.len() - 1,
                            at: last.text.len(),
                        };
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
                _ => {}
            }
        })
}

#[cfg(test)]
mod tests;
