use std::{borrow::Cow, process::ExitStatus, rc::Rc, sync::Arc};

use alacritty_terminal::{
    event::{Event, Notify, OnResize},
    event_loop::Notifier,
    grid::Scroll,
    sync::FairMutex,
    term::{Term, test::TermSize},
    vte::ansi::{ClearMode, Handler, Processor},
};
use futures::StreamExt;
use gpui::{
    App, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, Font, FontWeight,
    IntoElement, ParentElement, Pixels, Point, Render, Role, SharedString, Size, Styled,
    Subscription, Task, Window, div, font, prelude::*, px, size,
};
use web_time::Instant;

use super::{
    colors::Ink,
    frame::{Frame, frame},
    input,
    links::Target,
    paint,
    pty::{self, Launch, Listener, Session},
    search::{self, Search},
};
use crate::{
    motion,
    theme::{ActiveTheme, TextSize},
};

/// Line height over the text size.
const LEADING: f32 = 1.35;

/// No program types into a replay, so it shows no cursor.
const HIDE_CURSOR: &[u8] = b"\x1b[?25l";

/// What a terminal tells its host.
///
/// Platforms: macOS, Windows, Linux.
#[derive(Clone, Debug, PartialEq)]
pub enum TerminalEvent {
    /// The program set its title.
    Title(SharedString),
    /// The program ended.
    Exited(ExitStatus),
    /// The program rang the bell.
    Bell,
    /// A path a Cmd-press opened; URLs open in the browser.
    Open(Target),
    /// Cmd-F: the host shows its find widget.
    Find,
}

/// A terminal: a program on a pseudo-terminal, or replayed output, drawn cell by cell. Type to it, drag to select, Cmd-press a link.
///
/// Platforms: macOS, Windows, Linux.
///
/// ```
/// use ely_terminal::Terminal;
/// use gpui::{App, AppContext, Entity};
///
/// fn replayed(cx: &mut App) -> Entity<Terminal> {
///     cx.new(|cx| Terminal::replay(b"$ ls\r\nCargo.toml  src\r\n", 80, 24, cx))
/// }
/// ```
pub struct Terminal {
    pub(crate) term: Arc<FairMutex<Term<Listener>>>,
    pub(crate) pty: Option<Notifier>,
    pub(crate) focus: FocusHandle,
    title: SharedString,
    program_title: Option<SharedString>,
    exited: Option<ExitStatus>,
    /// Columns and lines.
    pub(crate) size: (usize, usize),
    pub(crate) cell: Size<Pixels>,
    /// The cell's whole pixels, as last sent to the program with the grid's size.
    pub(crate) sent_cell: (u16, u16),
    /// The code family in the weight and style the grid inherits, from the last render.
    pub(crate) font: Font,
    /// This grid's font family; otherwise the theme's monospace family.
    font_family: Option<SharedString>,
    /// This grid's text size in pixels; otherwise the theme's small text size.
    font_size: Option<f32>,
    /// This grid's font weight; otherwise the weight it inherits.
    font_weight: Option<FontWeight>,
    /// Cell height as a multiple of the text size.
    line_height: f32,
    /// The grid's top-left in the window, from the last paint.
    pub(crate) origin: Point<Pixels>,
    pub(crate) shown: Rc<Frame>,
    pub(crate) search: Search,
    /// The link under the pointer while Cmd is held: its row, columns and target.
    pub(crate) hovered: Option<(usize, std::ops::Range<usize>, Target)>,
    /// Wheel pixels not yet a whole line.
    pub(crate) rest: Pixels,
    /// Whether a press here started the drag that selects.
    pub(crate) selecting: bool,
    /// The buttons the program took on a press; each one's release goes to the program.
    pub(crate) captured: Vec<gpui::MouseButton>,
    /// Whether the grid had focus at the last change a program could hear of.
    pub(crate) focused: bool,
    focus_in: Option<Subscription>,
    focus_out: Option<Subscription>,
    /// What a replayed grid would have sent its program, for tests.
    #[cfg(test)]
    pub(crate) sent: Vec<u8>,
    /// The program's process id while it runs.
    child: Option<u32>,
    bell: Option<Instant>,
    _events: Task<()>,
}

impl EventEmitter<TerminalEvent> for Terminal {}

impl Focusable for Terminal {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Terminal {
    /// Starts `launch` on a pseudo-terminal; the first layout sizes its grid to the box.
    pub fn spawn(launch: Launch, cx: &mut Context<Self>) -> anyhow::Result<Self> {
        let size = (80, 24);
        let session = pty::spawn(&launch, TermSize::new(size.0, size.1), (8, 16))?;
        Ok(Self::new(session, size, "Terminal".into(), cx))
    }

    /// Output recorded elsewhere, escape codes and all, on a grid of `columns` by `lines` no process feeds.
    pub fn replay(bytes: &[u8], columns: usize, lines: usize, cx: &mut Context<Self>) -> Self {
        let session = pty::detached(TermSize::new(columns, lines));
        {
            let mut term = session.term.lock();
            let mut parser: Processor = Processor::new();
            parser.advance(&mut *term, bytes);
            parser.advance(&mut *term, HIDE_CURSOR);
        }
        Self::new(session, (columns, lines), "Output".into(), cx)
    }

    fn new(
        session: Session,
        size: (usize, usize),
        title: SharedString,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut events = session.events;
        let task = cx.spawn(async move |this, cx| {
            while let Some(first) = events.next().await {
                let mut batch = vec![first];
                while let Ok(more) = events.try_recv() {
                    batch.push(more);
                }
                if this
                    .update(cx, |terminal, cx| terminal.handle(batch, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            term: session.term,
            pty: session.pty,
            focus: cx.focus_handle().tab_stop(true),
            title,
            program_title: None,
            exited: None,
            size,
            cell: size_of_cell(),
            sent_cell: (0, 0),
            origin: Point::default(),
            shown: Rc::default(),
            search: Search::default(),
            hovered: None,
            rest: Pixels::ZERO,
            selecting: false,
            captured: Vec::new(),
            focused: false,
            #[cfg(test)]
            sent: Vec::new(),
            child: session.child,
            focus_in: None,
            focus_out: None,
            bell: None,
            font: Font::default(),
            font_family: None,
            font_size: None,
            font_weight: None,
            line_height: LEADING,
            _events: task,
        }
    }

    /// This grid's font family; otherwise the theme's monospace family.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// This grid's text size in pixels; otherwise the theme's small text size.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = positive(size, "font size");
        self
    }

    /// This grid's font weight; otherwise the weight it inherits.
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.font_weight = Some(weight);
        self
    }

    /// Cell height as a multiple of the text size; defaults to 1.35.
    pub fn line_height(mut self, multiplier: f32) -> Self {
        self.line_height = positive(multiplier, "line height").unwrap_or(LEADING);
        self
    }

    /// Changes only this grid's typography and refits the running program on the next paint.
    pub fn set_typography(
        &mut self,
        family: SharedString,
        size: f32,
        weight: FontWeight,
        line_height: f32,
        cx: &mut Context<Self>,
    ) {
        let size = positive(size, "font size");
        let line_height = positive(line_height, "line height").unwrap_or(LEADING);
        if self.font_family.as_ref() == Some(&family)
            && self.font_size == size
            && self.font_weight == Some(weight)
            && self.line_height == line_height
        {
            return;
        }
        self.font_family = Some(family);
        self.font_size = size;
        self.font_weight = Some(weight);
        self.line_height = line_height;
        cx.notify();
    }

    /// Title to show: initial "Terminal"/"Output", program title, or "Terminal" after empty/reset.
    pub fn title(&self) -> &SharedString {
        &self.title
    }

    /// The title the program set, or `None` when it has not set one or has reset it.
    pub fn program_title(&self) -> Option<&SharedString> {
        self.program_title.as_ref()
    }

    /// How the program ended, once it has.
    pub fn exit_status(&self) -> Option<ExitStatus> {
        self.exited
    }

    /// The running program's process id, or `None` for replayed output or after it exits or shuts down.
    pub fn process_id(&self) -> Option<u32> {
        self.child
    }

    /// Stops handling the program's events and asks its reader to stop, once; a second call does nothing.
    ///
    /// Events already emitted when it is called can still reach subscribers. On Unix the reader sends SIGHUP and waits for the program, so one that ignores SIGHUP keeps running and keeps the pseudo-terminal open. Dropping the terminal calls it.
    pub fn shutdown(&mut self) {
        self._events = Task::ready(());
        if let Some(pty) = self.pty.take()
            && pty
                .0
                .send(alacritty_terminal::event_loop::Msg::Shutdown)
                .is_err()
        {
            crate::debug!("terminal: the program had already ended");
        }
        self.child = None;
    }

    /// The screen's text as it shows now, trailing spaces gone.
    pub fn text(&self) -> String {
        self.shown.text()
    }

    /// Sends bytes to the program, as typing would.
    pub fn write(&mut self, bytes: impl Into<Cow<'static, [u8]>>) {
        match &self.pty {
            Some(pty) => pty.notify(bytes),
            None => {
                crate::debug!("terminal: input to a replayed grid");
                #[cfg(test)]
                {
                    let bytes: Cow<'static, [u8]> = bytes.into();
                    self.sent.extend_from_slice(&bytes);
                }
            }
        }
    }

    /// Clears the screen and the scrollback; a shell redraws its prompt.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.search = Search::default();
        self.hovered = None;
        {
            let mut term = self.term.lock();
            term.clear_screen(ClearMode::Saved);
            if self.pty.is_none() {
                term.clear_screen(ClearMode::All);
            }
        }
        if self.pty.is_some() {
            self.write(&b"\x0c"[..]);
        }
        crate::info!("terminal: cleared");
        cx.notify();
    }

    pub(crate) fn scroll(&mut self, scroll: Scroll, cx: &mut Context<Self>) {
        let mut term = self.term.lock();
        search::scroll_view(&mut self.search, &mut term, |term| {
            term.scroll_display(scroll)
        });
        drop(term);
        self.hovered = None;
        cx.notify();
    }

    /// Fits the grid to `columns` by `lines`, and tells the program.
    pub(crate) fn resize(&mut self, columns: usize, lines: usize) {
        let size = (columns.max(2), lines.max(1));
        let cell = (
            f32::from(self.cell.width).round() as u16,
            f32::from(self.cell.height).round() as u16,
        );
        if size == self.size && cell == self.sent_cell {
            return;
        }
        self.hovered = None;
        if size != self.size {
            self.size = size;
            self.term.lock().resize(TermSize::new(size.0, size.1));
            self.search.stale(true);
        }
        self.sent_cell = cell;
        if let Some(pty) = &mut self.pty {
            pty.on_resize(pty::window_size(&TermSize::new(size.0, size.1), cell));
        }
        crate::debug!("terminal: {} by {}", columns, lines);
    }

    pub(crate) fn handle(&mut self, events: Vec<Event>, cx: &mut Context<Self>) {
        let drawn = events
            .iter()
            .any(|event| !matches!(event, Event::MouseCursorDirty | Event::CursorBlinkingChange));
        for event in events {
            match event {
                Event::Wakeup => {
                    self.hovered = None;
                    self.search.stale(false);
                }
                Event::MouseCursorDirty | Event::CursorBlinkingChange => {}
                Event::Title(title) => {
                    let program = (!title.trim().is_empty()).then(|| SharedString::from(title));
                    self.program_title = program.clone();
                    self.title = program.unwrap_or_else(|| "Terminal".into());
                    cx.emit(TerminalEvent::Title(self.title.clone()));
                }
                Event::ResetTitle => {
                    self.program_title = None;
                    self.title = "Terminal".into();
                    cx.emit(TerminalEvent::Title(self.title.clone()));
                }
                Event::Bell => {
                    self.bell = Some(Instant::now());
                    cx.emit(TerminalEvent::Bell);
                }
                Event::ClipboardStore(_, text) => {
                    cx.write_to_clipboard(ClipboardItem::new_string(text))
                }
                Event::ClipboardLoad(_, reply) => {
                    let text = cx
                        .read_from_clipboard()
                        .and_then(|item| item.text())
                        .unwrap_or_default();
                    self.write(reply(&text).into_bytes());
                }
                Event::ColorRequest(index, reply) => {
                    let ink = Ink::new(&cx.theme().colors);
                    let rgb = ink.query(index, self.term.lock().colors());
                    self.write(reply(rgb).into_bytes());
                }
                Event::TextAreaSizeRequest(reply) => {
                    let cell = (
                        f32::from(self.cell.width).round() as u16,
                        f32::from(self.cell.height).round() as u16,
                    );
                    let size = TermSize::new(self.size.0, self.size.1);
                    self.write(reply(pty::window_size(&size, cell)).into_bytes());
                }
                Event::PtyWrite(text) => self.write(text.into_bytes()),
                Event::ChildExit(status) => {
                    crate::info!("terminal: the program ended, code {:?}", status.code());
                    self.exited = Some(status);
                    self.child = None;
                    cx.emit(TerminalEvent::Exited(status));
                }
                Event::Exit => {
                    self.child = None;
                    crate::info!("terminal: the grid closed");
                }
            }
        }
        if drawn {
            cx.notify();
        }
    }
}

/// A cell before the first layout measures one.
fn size_of_cell() -> Size<Pixels> {
    size(Pixels::from(8.0), Pixels::from(16.0))
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl Render for Terminal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.focus_in.is_none() || self.focus_out.is_none() {
            let focus = self.focus.clone();
            self.focus_in =
                Some(cx.on_focus(&focus, window, |terminal, _, _| terminal.report_focus(true)));
            self.focus_out = Some(cx.on_blur(&focus, window, |terminal, _, _| {
                terminal.report_focus(false)
            }));
            // A grid focused before these subscriptions took effect still reports its arrival.
            self.report_focus(window.is_window_active() && self.focus.is_focused(window));
        }
        if self.refresh_search() {
            // A host reading the matches hears what this draw found.
            cx.defer_in(window, |_, _, cx| cx.notify());
        }
        let theme = cx.theme();
        let ink = Ink::new(&theme.colors);
        let text = theme.text_size(TextSize::Sm);
        let inherited = window.text_style();
        let family = self
            .font_family
            .clone()
            .unwrap_or_else(|| theme.mono_family.clone());
        let mono = Font {
            weight: self.font_weight.unwrap_or(inherited.font_weight),
            style: inherited.font_style,
            ..font(family)
        };
        let pixels = self
            .font_size
            .map(px)
            .unwrap_or_else(|| text.to_pixels(window.rem_size()));
        let resolved = window.text_system().resolve_font(&mono);
        let advance = match window.text_system().advance(resolved, pixels, 'm') {
            Ok(advance) => advance.width,
            Err(_) => {
                crate::error!("terminal: no advance for the code font; cells guessed");
                pixels * 0.6
            }
        };
        // A cell keeps a pixel, so a tiny size or leading never fits endless lines.
        let floor = theme.hairline();
        let cell = size(
            advance.max(floor),
            (pixels * self.line_height).round().max(floor),
        );
        // A new cell moves every link from under the pointer.
        if cell != self.cell {
            self.hovered = None;
        }
        self.cell = cell;
        let (found, current) = self.search.visible();
        self.shown = Rc::new(frame(&self.term.lock(), &ink, found, current));
        if let Some((row, columns, target)) = self.hovered.clone()
            && !self
                .link_at(row, columns.start)
                .is_some_and(|(_, shown, found)| shown == columns && found == target)
        {
            self.hovered = None;
        }
        let flash = self.bell.and_then(|rang| {
            let lasting = motion::duration(motion::SLOW, cx);
            let spent = rang.elapsed();
            (spent < lasting).then(|| 1.0 - spent.as_secs_f32() / lasting.as_secs_f32())
        });
        if flash.is_some() {
            window.request_animation_frame();
        }
        let colors = theme.colors.clone();
        self.font = mono.clone();
        let look = paint::Look {
            font: mono,
            size: pixels,
            cell: self.cell,
            focused: self.focus.is_focused(window),
            caret: colors.focus,
            caret_width: theme.caret_width().to_pixels(window.rem_size()),
            rule: theme.underline_thickness(),
            selection: colors.selection,
            found: colors.warning.opacity(0.25),
            current: colors.warning.opacity(0.55),
            link: colors.link,
        };
        let root = div()
            .id(("terminal", cx.entity_id()))
            .role(Role::Terminal)
            .aria_label(self.title.clone())
            .key_context(input::CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .p_2()
            .bg(ink.bg)
            .when_some(flash, |root, left| {
                root.bg(ink.bg.blend(colors.warning.opacity(0.12 * left)))
            })
            .when(self.hovered.is_some(), |root| root.cursor_pointer())
            .child(paint::grid(
                cx.entity(),
                self.shown.clone(),
                self.hovered.clone(),
                look,
            ));
        input::listen(root, cx)
    }
}

/// A size or multiplier a host gave, if it is above zero and its square finite; otherwise an error names it.
fn positive(value: f32, what: &'static str) -> Option<f32> {
    // A finite square keeps any size times any leading finite.
    if value > 0.0 && (value * value).is_finite() {
        return Some(value);
    }
    crate::error!(
        "terminal: {} {} is not above zero or is too large; the default stays",
        what,
        value
    );
    None
}
