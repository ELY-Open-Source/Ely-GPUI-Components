use std::ops::Range;

use alacritty_terminal::{
    grid::Scroll,
    index::{Column, Line, Point as Cell, Side},
    selection::{Selection, SelectionType},
    term::{Term, TermMode},
};
use gpui::{
    App, Bounds, ClipboardItem, Context, EntityInputHandler, InteractiveElement, KeyBinding,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ModifiersChangedEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, NoAction, Pixels, Point, ScrollEvent,
    UTF16Selection, Window, actions,
};

use super::{
    keys,
    links::Target,
    mouse, search,
    view::{Terminal, TerminalEvent},
};

actions!(
    ely_terminal,
    [
        SendTab,
        SendBackTab,
        Copy,
        Paste,
        Clear,
        PageUp,
        PageDown,
        Find
    ]
);

pub(crate) const CONTEXT: &str = "ElyTerminal";

/// Tab and Shift-Tab reach the program as keys here, ahead of focus moves; the rest are the app's own.
///
/// Platforms: macOS, Windows, Linux.
pub fn bind_keys(cx: &mut App) {
    let context = Some(CONTEXT);
    let (copy, paste, clear, find) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-v", "cmd-k", "cmd-f")
    } else {
        (
            "ctrl-shift-c",
            "ctrl-shift-v",
            "ctrl-shift-k",
            "ctrl-shift-f",
        )
    };
    cx.bind_keys([
        // NoAction out-ranks the focus moves, so the key listener encodes Tab with its repeats.
        KeyBinding::new("tab", NoAction, context),
        KeyBinding::new("shift-tab", NoAction, context),
        KeyBinding::new(copy, Copy, context),
        KeyBinding::new(paste, Paste, context),
        KeyBinding::new(clear, Clear, context),
        KeyBinding::new("shift-pageup", PageUp, context),
        KeyBinding::new("shift-pagedown", PageDown, context),
        KeyBinding::new(find, Find, context),
    ]);
}

pub(crate) fn listen<E: InteractiveElement>(root: E, cx: &mut Context<Terminal>) -> E {
    root.on_action(cx.listener(|terminal, _: &SendTab, _, cx| terminal.tab(false, cx)))
        .on_action(cx.listener(|terminal, _: &SendBackTab, _, cx| terminal.tab(true, cx)))
        .on_action(cx.listener(|terminal, _: &Copy, _, cx| terminal.copy(cx)))
        .on_action(cx.listener(|terminal, _: &Paste, _, cx| terminal.paste(cx)))
        .on_action(cx.listener(|terminal, _: &Clear, _, cx| terminal.clear(cx)))
        .on_action(cx.listener(|terminal, _: &PageUp, _, cx| terminal.scroll(Scroll::PageUp, cx)))
        .on_action(
            cx.listener(|terminal, _: &PageDown, _, cx| terminal.scroll(Scroll::PageDown, cx)),
        )
        .on_action(cx.listener(|_, _: &Find, _, cx| cx.emit(TerminalEvent::Find)))
        .on_key_down(cx.listener(Terminal::key_down))
        .on_key_up(cx.listener(Terminal::key_up))
        .on_mouse_down(MouseButton::Left, cx.listener(Terminal::press))
        .on_mouse_down(MouseButton::Middle, cx.listener(Terminal::press))
        .on_mouse_down(MouseButton::Right, cx.listener(Terminal::press))
        .on_mouse_move(cx.listener(Terminal::moved))
        .on_mouse_up(MouseButton::Left, cx.listener(Terminal::release))
        .on_mouse_up(MouseButton::Middle, cx.listener(Terminal::release))
        .on_mouse_up(MouseButton::Right, cx.listener(Terminal::release))
        // A press the program took ends where the pointer lets go, in the grid or not.
        .on_mouse_up_out(MouseButton::Left, cx.listener(Terminal::release))
        .on_mouse_up_out(MouseButton::Middle, cx.listener(Terminal::release))
        .on_mouse_up_out(MouseButton::Right, cx.listener(Terminal::release))
        .on_scroll(cx.listener(Terminal::wheel))
        .on_modifiers_changed(
            cx.listener(|terminal, event: &ModifiersChangedEvent, _, cx| {
                if !event.modifiers.platform && terminal.hovered.take().is_some() {
                    cx.notify();
                }
            }),
        )
}

impl Terminal {
    /// Bytes from the keyboard: back to the newest line, no selection.
    pub(crate) fn input(&mut self, bytes: Vec<u8>, cx: &mut Context<Self>) {
        {
            let mut term = self.term.lock();
            let bottom = |term: &mut Term<_>| term.scroll_display(Scroll::Bottom);
            search::scroll_view(&mut self.search, &mut term, bottom);
            term.selection = None;
        }
        self.hovered = None;
        self.write(bytes);
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let mode = *self.term.lock().mode();
        let kind = if event.is_held {
            keys::Event::Repeat
        } else {
            keys::Event::Press
        };
        if let Some(bytes) = keys::bytes(&event.keystroke, mode, kind) {
            self.input(bytes, cx);
            cx.stop_propagation();
        }
    }

    /// Tab or Shift-Tab, for an app that binds them to these actions.
    fn tab(&mut self, shift: bool, cx: &mut Context<Self>) {
        let mode = *self.term.lock().mode();
        if let Some(bytes) = tab_bytes(shift, mode) {
            self.input(bytes, cx);
        }
    }

    fn key_up(&mut self, event: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let mode = *self.term.lock().mode();
        if let Some(bytes) = keys::bytes(&event.keystroke, mode, keys::Event::Release) {
            self.send(bytes);
            cx.stop_propagation();
        }
    }

    /// Bytes a program hears besides typing: no scrollback jump, no selection change, no repaint.
    fn send(&mut self, bytes: Vec<u8>) {
        self.write(bytes);
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.term.lock().selection_to_string() {
            crate::info!("terminal: copied {} characters", text.chars().count());
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let bracketed = self.term.lock().mode().contains(TermMode::BRACKETED_PASTE);
        self.input(keys::paste(&text, bracketed), cx);
    }

    /// The cell under a window point, and which half of it.
    fn cell_at(&self, position: Point<Pixels>) -> (usize, Cell, Side) {
        let x = ((position.x - self.origin.x) / self.cell.width).max(0.0);
        let y = ((position.y - self.origin.y) / self.cell.height).max(0.0);
        let (columns, lines) = self.size;
        let (column, row) = ((x as usize).min(columns - 1), (y as usize).min(lines - 1));
        let offset = self.term.lock().grid().display_offset() as i32;
        let side = if x.fract() < 0.5 {
            Side::Left
        } else {
            Side::Right
        };
        (
            row,
            Cell::new(Line(row as i32 - offset), Column(column)),
            side,
        )
    }

    /// The link a row shows at `column`: its columns and target.
    pub(crate) fn link_at(
        &self,
        row: usize,
        column: usize,
    ) -> Option<(usize, Range<usize>, Target)> {
        if let Some(link) = self
            .shown
            .explicit_links
            .iter()
            .find(|link| link.row == row && link.columns.contains(&column))
        {
            return Some((row, link.columns.clone(), link.target.clone()));
        }
        let (columns, target) = self.shown.automatic_link_at(row, column)?;
        Some((row, columns, target))
    }

    /// The cell a mouse report names: its column and its row in the grid.
    fn address(&self, position: Point<Pixels>) -> (usize, usize) {
        let (row, cell, _) = self.cell_at(position);
        (cell.column.0, row)
    }

    /// Notes the grid's focus; a change reaches a program that asked with DECSET 1004.
    pub(crate) fn report_focus(&mut self, focused: bool) {
        let was = std::mem::replace(&mut self.focused, focused);
        let mode = *self.term.lock().mode();
        if let Some(report) = focus_report(was, focused, mode) {
            self.send(report.to_vec());
        }
    }

    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (row, cell, side) = self.cell_at(event.position);
        window.focus(&self.focus, cx);
        if event.modifiers.platform
            && let Some((_, _, target)) = self.link_at(row, cell.column.0)
        {
            crate::info!(
                "terminal: open {}",
                match &target {
                    Target::Url(_) => "an address",
                    Target::Path { .. } => "a file",
                }
            );
            match &target {
                Target::Url(url) => cx.open_url(url),
                Target::Path { .. } => cx.emit(TerminalEvent::Open(target)),
            }
            return;
        }
        let mode = *self.term.lock().mode();
        // A program that takes the pointer hears the press; Shift selects locally instead.
        if mouse::reporting(mode) && !event.modifiers.shift {
            if let Some(report) =
                mouse::press(event.button, &event.modifiers, cell.column.0, row, mode)
            {
                if !self.captured.contains(&event.button) {
                    self.captured.push(event.button);
                }
                self.term.lock().selection = None;
                self.send(report);
            }
            return;
        }
        if event.button != MouseButton::Left {
            return;
        }
        let kind = match event.click_count {
            2 => SelectionType::Semantic,
            count if count >= 3 => SelectionType::Lines,
            _ => SelectionType::Simple,
        };
        self.term.lock().selection = Some(Selection::new(kind, cell, side));
        self.selecting = true;
        cx.notify();
    }

    fn release(&mut self, event: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        let Some(held) = self
            .captured
            .iter()
            .position(|button| *button == event.button)
        else {
            if event.button == MouseButton::Left {
                self.selecting = false;
            }
            return;
        };
        self.captured.remove(held);
        let (column, row) = self.address(event.position);
        let mode = *self.term.lock().mode();
        if let Some(report) = mouse::release(event.button, &event.modifiers, column, row, mode) {
            self.send(report);
        }
    }

    fn moved(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let (row, cell, side) = self.cell_at(event.position);
        let mode = *self.term.lock().mode();
        // A drag reports only a button the program took; a press made elsewhere is not its.
        let reported = match event.pressed_button {
            Some(button) => self.captured.contains(&button),
            None => mouse::reporting(mode) && !event.modifiers.shift,
        };
        if reported {
            if let Some(report) = mouse::drag(
                event.pressed_button,
                &event.modifiers,
                cell.column.0,
                row,
                mode,
            ) {
                self.send(report);
            }
            return;
        }
        if self.selecting && event.pressed_button == Some(MouseButton::Left) {
            if let Some(selection) = self.term.lock().selection.as_mut() {
                selection.update(cell, side);
            }
            cx.notify();
            return;
        }
        let hovered = event
            .modifiers
            .platform
            .then(|| self.link_at(row, cell.column.0))
            .flatten();
        if hovered != self.hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    fn wheel(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.rest += event.delta.pixel_delta(self.cell.height).y;
        let lines = (self.rest / self.cell.height).trunc() as i32;
        if lines == 0 {
            return;
        }
        self.rest -= self.cell.height * lines as f32;
        let mode = *self.term.lock().mode();
        if mouse::reporting(mode) && !event.modifiers.shift {
            let (column, row) = self.address(event.position);
            if let Some(report) = mouse::wheel(lines > 0, &event.modifiers, column, row, mode) {
                for _ in 0..lines.unsigned_abs() {
                    self.send(report.clone());
                }
            }
            return;
        }
        if mode.contains(TermMode::ALT_SCREEN) && mode.contains(TermMode::ALTERNATE_SCROLL) {
            let arrow: &[u8] = match (lines > 0, mode.contains(TermMode::APP_CURSOR)) {
                (true, true) => b"\x1bOA",
                (true, false) => b"\x1b[A",
                (false, true) => b"\x1bOB",
                (false, false) => b"\x1b[B",
            };
            self.write(arrow.repeat(lines.unsigned_abs() as usize));
        } else {
            self.scroll(Scroll::Delta(lines), cx);
        }
    }
}

/// A bound Tab or Shift-Tab as the key listener would encode it, so the kitty protocol hears it as a key.
fn tab_bytes(shift: bool, mode: TermMode) -> Option<Vec<u8>> {
    let keystroke = Keystroke {
        modifiers: Modifiers {
            shift,
            ..Modifiers::default()
        },
        key: "tab".into(),
        key_char: None,
    };
    keys::bytes(&keystroke, mode, keys::Event::Press)
}

/// What a program hears as the grid's focus turns `focused`: a report on a change, when it asked with DECSET 1004.
fn focus_report(was: bool, focused: bool, mode: TermMode) -> Option<&'static [u8]> {
    let report: &'static [u8] = if focused { b"\x1b[I" } else { b"\x1b[O" };
    (was != focused && mode.contains(TermMode::FOCUS_IN_OUT)).then_some(report)
}

impl EntityInputHandler for Terminal {
    /// Option is Alt in the terminal, so its combinations are key input, not characters the IME
    /// should translate: with Option held the input context must not see printable keys. A grid
    /// reporting every key as an escape code also types nothing through the input context.
    fn accepts_text_input(&self, window: &mut Window, _: &mut Context<Self>) -> bool {
        !window.modifiers().alt
            && !self
                .term
                .lock()
                .mode()
                .contains(TermMode::REPORT_ALL_KEYS_AS_ESC)
    }

    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        None
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: 0..0,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.input(text.as_bytes().to_vec(), cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (row, column, _) = self.shown.cursor?;
        let origin = self.origin
            + gpui::point(
                self.cell.width * column as f32,
                self.cell.height * row as f32,
            );
        Some(Bounds::new(origin, self.cell))
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::term::TermMode;

    use super::{focus_report, tab_bytes};

    #[test]
    fn a_bound_tab_follows_the_negotiated_protocol() {
        assert_eq!(tab_bytes(false, TermMode::empty()), Some(b"\t".to_vec()));
        assert_eq!(tab_bytes(true, TermMode::empty()), Some(b"\x1b[Z".to_vec()));
        let all = TermMode::DISAMBIGUATE_ESC_CODES | TermMode::REPORT_ALL_KEYS_AS_ESC;
        assert_eq!(tab_bytes(false, all), Some(b"\x1b[9u".to_vec()));
        assert_eq!(tab_bytes(true, all), Some(b"\x1b[9;2u".to_vec()));
    }

    #[test]
    fn focus_reports_arrival_and_departure() {
        let asked = TermMode::FOCUS_IN_OUT;
        assert_eq!(focus_report(false, true, asked), Some(b"\x1b[I".as_slice()));
        assert_eq!(focus_report(true, false, asked), Some(b"\x1b[O".as_slice()));
        assert_eq!(
            focus_report(true, true, asked),
            None,
            "no change, no report"
        );
        assert_eq!(
            focus_report(false, true, TermMode::empty()),
            None,
            "only a program that asked hears it"
        );
    }
}
