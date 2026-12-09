//! Mouse reports for a program that asked for them: the SGR form, or xterm's older bytes.

use alacritty_terminal::term::TermMode;
use gpui::{Modifiers, MouseButton};

/// The button number the protocol gives a press, or three for no button.
fn button(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        _ => 3,
    }
}

/// The modifiers the mouse protocol carries: Shift, Alt and Control, in bits four, eight and
/// sixteen.
fn modifiers(modifiers: &Modifiers) -> u8 {
    u8::from(modifiers.shift) * 4 + u8::from(modifiers.alt) * 8 + u8::from(modifiers.control) * 16
}

/// A button event as one report: its bits, whether it ends a press, and where it happened.
fn report(mode: TermMode, bits: u8, release: bool, column: usize, row: usize) -> Vec<u8> {
    if mode.contains(TermMode::SGR_MOUSE) {
        let tail = if release { 'm' } else { 'M' };
        return format!("\x1b[<{bits};{};{}{tail}", column + 1, row + 1).into_bytes();
    }
    // The older form writes the button byte, then one byte per one-based coordinate, UTF-8 when asked.
    let (column, row) = (column + 1, row + 1);
    let mut report = Vec::from(b"\x1b[M".as_slice());
    report.push(32 + bits);
    if mode.contains(TermMode::UTF8_MOUSE) {
        push_utf8(&mut report, 32 + column.min(2015));
        push_utf8(&mut report, 32 + row.min(2015));
    } else {
        report.push(32 + column.min(223) as u8);
        report.push(32 + row.min(223) as u8);
    }
    report
}

/// A coordinate's byte after thirty-two as UTF-8: two bytes at most, since it stays under 2048.
fn push_utf8(report: &mut Vec<u8>, value: usize) {
    let value = value as u32;
    if value < 0x80 {
        report.push(value as u8);
    } else {
        report.push(0xc0 | (value >> 6) as u8);
        report.push(0x80 | (value & 0x3f) as u8);
    }
}

/// Whether the program takes button presses, drags and the wheel.
pub(crate) fn reporting(mode: TermMode) -> bool {
    mode.intersects(TermMode::MOUSE_MODE)
}

/// A button pressed at a cell: its number, the modifiers and motion left clear.
pub(crate) fn press(
    button: MouseButton,
    modifiers: &Modifiers,
    column: usize,
    row: usize,
    mode: TermMode,
) -> Option<Vec<u8>> {
    reporting(mode).then(|| {
        report(
            mode,
            self::button(button) + self::modifiers(modifiers),
            false,
            column,
            row,
        )
    })
}

/// A button released: SGR names it; the older form sends the release number three.
pub(crate) fn release(
    button: MouseButton,
    modifiers: &Modifiers,
    column: usize,
    row: usize,
    mode: TermMode,
) -> Option<Vec<u8>> {
    if !reporting(mode) {
        return None;
    }
    let released = if mode.contains(TermMode::SGR_MOUSE) {
        self::button(button)
    } else {
        3
    };
    Some(report(
        mode,
        released + self::modifiers(modifiers),
        mode.contains(TermMode::SGR_MOUSE),
        column,
        row,
    ))
}

/// The pointer moved over a cell: with a button when the program asks for drags, without one
/// only when it asks for every move.
pub(crate) fn drag(
    pressed: Option<MouseButton>,
    modifiers: &Modifiers,
    column: usize,
    row: usize,
    mode: TermMode,
) -> Option<Vec<u8>> {
    let wanted = match pressed {
        Some(_) => mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION),
        None => mode.contains(TermMode::MOUSE_MOTION),
    };
    if !wanted || !reporting(mode) {
        return None;
    }
    let bits = pressed.map_or(3, button) + 32 + self::modifiers(modifiers);
    Some(report(mode, bits, false, column, row))
}

/// The wheel turned at a cell: buttons sixty-four and sixty-five, not local scrollback.
pub(crate) fn wheel(
    up: bool,
    modifiers: &Modifiers,
    column: usize,
    row: usize,
    mode: TermMode,
) -> Option<Vec<u8>> {
    let bits = if up { 64 } else { 65 } + self::modifiers(modifiers);
    reporting(mode).then(|| report(mode, bits, false, column, row))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held() -> Modifiers {
        Modifiers {
            shift: true,
            alt: false,
            control: true,
            platform: false,
            function: false,
        }
    }

    #[test]
    fn sgr_names_the_button_and_the_cell() {
        let mode = TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE;
        assert_eq!(
            press(MouseButton::Left, &Modifiers::default(), 2, 4, mode),
            Some(b"\x1b[<0;3;5M".to_vec())
        );
        assert_eq!(
            press(MouseButton::Right, &held(), 2, 4, mode),
            Some(b"\x1b[<22;3;5M".to_vec()),
            "right is two, plus shift and control"
        );
        assert_eq!(
            release(MouseButton::Left, &Modifiers::default(), 2, 4, mode),
            Some(b"\x1b[<0;3;5m".to_vec())
        );
        assert_eq!(
            wheel(true, &Modifiers::default(), 2, 4, mode),
            Some(b"\x1b[<64;3;5M".to_vec())
        );
        assert_eq!(
            wheel(false, &Modifiers::default(), 2, 4, mode),
            Some(b"\x1b[<65;3;5M".to_vec())
        );
    }

    #[test]
    fn older_reports_pack_the_button_and_cell_in_one_byte_each() {
        let mode = TermMode::MOUSE_REPORT_CLICK;
        assert_eq!(
            press(MouseButton::Left, &Modifiers::default(), 0, 0, mode),
            Some(b"\x1b[M !!".to_vec()),
            "the top-left cell is column one, row one"
        );
        assert_eq!(
            press(MouseButton::Left, &Modifiers::default(), 1, 2, mode),
            Some(b"\x1b[M \"#".to_vec())
        );
        assert_eq!(
            release(MouseButton::Left, &Modifiers::default(), 1, 2, mode),
            Some(b"\x1b[M#\"#".to_vec())
        );
        assert_eq!(
            wheel(true, &Modifiers::default(), 1, 2, mode),
            Some(b"\x1b[M`\"#".to_vec())
        );
    }

    #[test]
    fn older_reports_carry_motion_as_sgr_does() {
        let none = Modifiers::default();
        assert_eq!(
            drag(Some(MouseButton::Left), &none, 0, 0, TermMode::MOUSE_DRAG),
            Some(b"\x1b[M@!!".to_vec()),
            "a drag adds thirty-two to its button"
        );
        assert_eq!(
            drag(
                Some(MouseButton::Right),
                &held(),
                1,
                2,
                TermMode::MOUSE_DRAG
            ),
            Some(b"\x1b[MV\"#".to_vec()),
            "right, moving, with shift and control"
        );
        assert_eq!(drag(None, &none, 0, 0, TermMode::MOUSE_DRAG), None);
        assert_eq!(
            drag(None, &none, 0, 0, TermMode::MOUSE_MOTION),
            Some(b"\x1b[MC!!".to_vec()),
            "a move with no button is button three"
        );
    }

    #[test]
    fn older_reports_clamp_each_coordinate_to_its_last_byte() {
        let far = |mode| press(MouseButton::Left, &Modifiers::default(), 5000, 5000, mode);
        assert_eq!(
            far(TermMode::MOUSE_REPORT_CLICK),
            Some(b"\x1b[M \xff\xff".to_vec())
        );
        let utf8 = far(TermMode::MOUSE_REPORT_CLICK | TermMode::UTF8_MOUSE).unwrap();
        assert_eq!(
            String::from_utf8(utf8[4..].to_vec()).unwrap(),
            "\u{7ff}\u{7ff}",
            "UTF-8 coordinates stop at 2047, two bytes each"
        );
    }

    #[test]
    fn motion_waits_for_the_mode_that_asked_for_it() {
        let click = TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE;
        let dragging = TermMode::MOUSE_DRAG | TermMode::SGR_MOUSE;
        let motion = TermMode::MOUSE_MOTION | TermMode::SGR_MOUSE;
        assert_eq!(drag(None, &Modifiers::default(), 0, 0, click), None);
        assert_eq!(
            drag(None, &Modifiers::default(), 0, 0, dragging),
            None,
            "dragging without a button waits for every-move mode"
        );
        assert_eq!(
            drag(
                Some(MouseButton::Left),
                &Modifiers::default(),
                0,
                0,
                dragging
            ),
            Some(b"\x1b[<32;1;1M".to_vec())
        );
        assert_eq!(
            drag(None, &Modifiers::default(), 0, 0, motion),
            Some(b"\x1b[<35;1;1M".to_vec())
        );
        assert_eq!(
            press(MouseButton::Left, &Modifiers::default(), 0, 0, motion),
            Some(b"\x1b[<0;1;1M".to_vec())
        );
    }

    #[test]
    fn nothing_reports_without_a_mouse_mode() {
        assert_eq!(
            press(
                MouseButton::Left,
                &Modifiers::default(),
                0,
                0,
                TermMode::empty()
            ),
            None
        );
        assert_eq!(
            wheel(true, &Modifiers::default(), 0, 0, TermMode::empty()),
            None
        );
        assert_eq!(
            drag(
                Some(MouseButton::Left),
                &Modifiers::default(),
                0,
                0,
                TermMode::empty()
            ),
            None
        );
    }
}
