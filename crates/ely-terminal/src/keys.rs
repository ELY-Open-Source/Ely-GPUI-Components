use alacritty_terminal::term::TermMode;
use gpui::Keystroke;

/// Cmd and Option keep their macOS meanings, readline's line keys and Alt's word moves, only there.
const MACOS: bool = cfg!(target_os = "macos");

/// When a key event reaches the program: a press, a held key repeating, or a release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Press,
    Repeat,
    Release,
}

/// The bytes a key event sends to the program: the kitty keyboard protocol when the program
/// negotiated it, xterm's legacy bytes otherwise; none when the app keeps the key or text input
/// types it.
///
/// A shifted alternate needs the unshifted key. gpui reports a shifted symbol as the typed
/// character with Shift consumed on macOS, Windows and Linux, so the symbol goes without its
/// alternate.
pub(crate) fn bytes(keystroke: &Keystroke, mode: TermMode, event: Event) -> Option<Vec<u8>> {
    if mode.intersects(TermMode::KITTY_KEYBOARD_PROTOCOL) {
        kitty(keystroke, mode, event)
    } else if event != Event::Release {
        legacy(keystroke, mode.contains(TermMode::APP_CURSOR))
    } else {
        // A program that did not negotiate the protocol hears no releases.
        None
    }
}

/// The bytes a key sends to a grid that did not negotiate the kitty keyboard protocol.
fn legacy(keystroke: &Keystroke, app_cursor: bool) -> Option<Vec<u8>> {
    let held = &keystroke.modifiers;
    if held.platform {
        if !MACOS || held.control || held.alt {
            return None;
        }
        // Cmd with a line-editing key sends readline's control byte.
        let sent = match keystroke.key.as_str() {
            "left" => "\x01",
            "right" => "\x05",
            "backspace" => "\x15",
            "delete" => "\x0b",
            _ => return None,
        };
        return Some(sent.as_bytes().to_vec());
    }
    let code = 1 + u8::from(held.shift) + 2 * u8::from(held.alt) + 4 * u8::from(held.control);
    let cursor = |end: char| match (code, app_cursor) {
        (1, true) => format!("\x1bO{end}"),
        (1, false) => format!("\x1b[{end}"),
        _ => format!("\x1b[1;{code}{end}"),
    };
    let tilde = |number: u8| match code {
        1 => format!("\x1b[{number}~"),
        _ => format!("\x1b[{number};{code}~"),
    };
    let function = |end: char| match code {
        1 => format!("\x1bO{end}"),
        _ => format!("\x1b[1;{code}{end}"),
    };
    let sent = match keystroke.key.as_str() {
        "enter" if held.alt => "\x1b\r".to_string(),
        "enter" => "\r".to_string(),
        "backspace" if held.control => "\x08".to_string(),
        "backspace" if held.alt => "\x1b\x7f".to_string(),
        "backspace" => "\x7f".to_string(),
        "tab" if held.shift => "\x1b[Z".to_string(),
        "tab" => "\t".to_string(),
        "escape" => "\x1b".to_string(),
        // Option is Alt here: left and right move by word, as Ghostty's macOS default.
        "left" if MACOS && held.alt && !held.control => "\x1bb".to_string(),
        "right" if MACOS && held.alt && !held.control => "\x1bf".to_string(),
        "up" => cursor('A'),
        "down" => cursor('B'),
        "right" => cursor('C'),
        "left" => cursor('D'),
        "home" => cursor('H'),
        "end" => cursor('F'),
        "insert" => tilde(2),
        "delete" => tilde(3),
        "pageup" => tilde(5),
        "pagedown" => tilde(6),
        "f1" => function('P'),
        "f2" => function('Q'),
        "f3" => function('R'),
        "f4" => function('S'),
        "f5" => tilde(15),
        "f6" => tilde(17),
        "f7" => tilde(18),
        "f8" => tilde(19),
        "f9" => tilde(20),
        "f10" => tilde(21),
        "f11" => tilde(23),
        "f12" => tilde(24),
        key if held.control => return control(key, held.alt),
        // Alt with a printable key sends Escape and the key's own character.
        key if held.alt => return alt(key, held.shift),
        // Text input types plain characters; fn alone does not encode.
        _ => return None,
    };
    Some(sent.into_bytes())
}

/// A key whose number comes from kitty's functional table rather than from text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Functional {
    /// `CSI 1 ; modifiers A` form, such as the arrow keys.
    Letter(char),
    /// `CSI number ; modifiers ~` form, such as Page Up.
    Tilde(u16),
    /// `CSI number ; modifiers u` form, for keys with only a private-use number.
    Codepoint(u16),
}

fn functional(key: &str) -> Option<Functional> {
    let found = match key {
        "up" => Functional::Letter('A'),
        "down" => Functional::Letter('B'),
        "right" => Functional::Letter('C'),
        "left" => Functional::Letter('D'),
        "home" => Functional::Letter('H'),
        "end" => Functional::Letter('F'),
        "f1" => Functional::Letter('P'),
        "f2" => Functional::Letter('Q'),
        // F3 has only the tilde form: CSI R is the cursor position report.
        "f3" => Functional::Tilde(13),
        "f4" => Functional::Letter('S'),
        "f5" => Functional::Tilde(15),
        "f6" => Functional::Tilde(17),
        "f7" => Functional::Tilde(18),
        "f8" => Functional::Tilde(19),
        "f9" => Functional::Tilde(20),
        "f10" => Functional::Tilde(21),
        "f11" => Functional::Tilde(23),
        "f12" => Functional::Tilde(24),
        "insert" => Functional::Tilde(2),
        "delete" => Functional::Tilde(3),
        "pageup" => Functional::Tilde(5),
        "pagedown" => Functional::Tilde(6),
        "f13" => Functional::Codepoint(57376),
        "f14" => Functional::Codepoint(57377),
        "f15" => Functional::Codepoint(57378),
        "f16" => Functional::Codepoint(57379),
        "f17" => Functional::Codepoint(57380),
        "f18" => Functional::Codepoint(57381),
        "f19" => Functional::Codepoint(57382),
        "f20" => Functional::Codepoint(57383),
        "f21" => Functional::Codepoint(57384),
        "f22" => Functional::Codepoint(57385),
        "f23" => Functional::Codepoint(57386),
        "f24" => Functional::Codepoint(57387),
        _ => return None,
    };
    Some(found)
}

/// Kitty's modifier field: one plus the held modifiers, shift lowest.
fn modifiers(keystroke: &Keystroke) -> u8 {
    let held = &keystroke.modifiers;
    1 + u8::from(held.shift) + 2 * u8::from(held.alt) + 4 * u8::from(held.control)
}

/// An event type sub-field, when the program asked for one.
fn event_field(event: Event) -> &'static str {
    match event {
        Event::Press => "",
        Event::Repeat => ":2",
        Event::Release => ":3",
    }
}

/// `CSI key ; modifiers [:event] ; text u`, the protocol's central escape code.
fn kitty_escape(
    code: u32,
    modifiers: u8,
    event: Event,
    shifted: Option<u32>,
    text: Option<String>,
) -> Vec<u8> {
    let mut key = code.to_string();
    if let Some(shifted) = shifted {
        key.push(':');
        key.push_str(&shifted.to_string());
    }
    let event = event_field(event);
    match (modifiers, event, text) {
        (1, "", None) => format!("\x1b[{key}u").into_bytes(),
        (1, "", Some(text)) => format!("\x1b[{key};;{text}u").into_bytes(),
        (1, event, None) => format!("\x1b[{key};1{event}u").into_bytes(),
        (modifiers, event, None) => format!("\x1b[{key};{modifiers}{event}u").into_bytes(),
        (modifiers, event, Some(text)) => {
            format!("\x1b[{key};{modifiers}{event};{text}u").into_bytes()
        }
    }
}

/// The bytes a key sends to a grid that negotiated the kitty keyboard protocol, with the
/// enhancements it asked for: disambiguation, event types, alternate keys, all keys as escape
/// codes and the text they carry.
fn kitty(keystroke: &Keystroke, mode: TermMode, event: Event) -> Option<Vec<u8>> {
    let held = &keystroke.modifiers;
    let types = mode.contains(TermMode::REPORT_EVENT_TYPES);
    if event == Event::Release && !types {
        return None;
    }
    // Without event types a repeat is what a press looks like.
    let event = if event == Event::Repeat && !types {
        Event::Press
    } else {
        event
    };
    // Cmd with a line-editing key stays the terminal's own.
    if held.platform {
        if !MACOS || held.control || held.alt || event != Event::Press {
            return None;
        }
        let sent = match keystroke.key.as_str() {
            "left" => "\x01",
            "right" => "\x05",
            "backspace" => "\x15",
            "delete" => "\x0b",
            _ => return None,
        };
        return Some(sent.as_bytes().to_vec());
    }
    let all = mode.contains(TermMode::REPORT_ALL_KEYS_AS_ESC);
    let alternates = mode.contains(TermMode::REPORT_ALTERNATE_KEYS);
    let associated = mode.contains(TermMode::REPORT_ASSOCIATED_TEXT);
    let modifiers = modifiers(keystroke);
    let key = keystroke.key.as_str();
    // A release carries no text; only presses and repeats do.
    let text = |character: Option<&str>| {
        (associated && event != Event::Release)
            .then(|| text_codepoints(character))
            .flatten()
    };
    if let Some(functional) = functional(key) {
        return Some(match functional {
            Functional::Letter(end) if modifiers == 1 && event == Event::Press => {
                format!("\x1b[{end}").into_bytes()
            }
            Functional::Letter(end) => {
                format!("\x1b[1;{modifiers}{}{end}", event_field(event)).into_bytes()
            }
            Functional::Tilde(number) if modifiers == 1 && event == Event::Press => {
                format!("\x1b[{number}~").into_bytes()
            }
            Functional::Tilde(number) => {
                format!("\x1b[{number};{modifiers}{}~", event_field(event)).into_bytes()
            }
            Functional::Codepoint(code) => {
                kitty_escape(u32::from(code), modifiers, event, None, None)
            }
        });
    }
    // Escape never ends a sequence in this protocol: it is a key like any other.
    if key == "escape" {
        return Some(kitty_escape(27, modifiers, event, None, None));
    }
    // Enter, Tab and Backspace keep their legacy bytes; with modifiers they are keys.
    if let Some(code) = match key {
        "enter" => Some(13_u32),
        "tab" => Some(9_u32),
        "backspace" => Some(127_u32),
        _ => None,
    } {
        // Without all keys as escapes they have no release, so `reset` still types after a crash.
        if !all && event == Event::Release {
            return None;
        }
        if modifiers == 1 && !all {
            return Some(vec![code as u8]);
        }
        return Some(kitty_escape(
            code,
            modifiers,
            event,
            None,
            text(keystroke.key_char.as_deref()),
        ));
    }
    let character = match key {
        "space" => Some(' '),
        key => single(key),
    }?;
    let code = character as u32;
    let typing = !held.control && !held.alt;
    if !all && typing {
        // Text input types printable characters; only modifiers make them keys.
        return None;
    }
    // The shifted key is the character the event types, or a letter's capital when it types none.
    let shifted = (alternates && held.shift)
        .then(|| {
            keystroke
                .key_char
                .as_deref()
                .and_then(single)
                .filter(|typed| *typed != character)
                .or_else(|| {
                    character
                        .is_ascii_lowercase()
                        .then(|| character.to_ascii_uppercase())
                })
        })
        .flatten()
        .map(u32::from);
    Some(kitty_escape(
        code,
        modifiers,
        event,
        shifted,
        text(keystroke.key_char.as_deref()),
    ))
}

/// A key that prints one character.
fn single(key: &str) -> Option<char> {
    let mut characters = key.chars();
    let character = characters.next()?;
    characters.next().is_none().then_some(character)
}

/// A typed character as the protocol carries it: Unicode code points, control codes left out.
fn text_codepoints(text: Option<&str>) -> Option<String> {
    let text = text?;
    if text.is_empty()
        || text.chars().any(|character| {
            (character as u32) < 0x20 || (0x7f..=0x9f).contains(&(character as u32))
        })
    {
        return None;
    }
    Some(
        text.chars()
            .map(|character| (character as u32).to_string())
            .collect::<Vec<_>>()
            .join(":"),
    )
}

/// Alt with a printable key: Escape and the character the key produces.
fn alt(key: &str, shift: bool) -> Option<Vec<u8>> {
    let mut sent = vec![0x1b];
    let character = match key {
        "space" => ' ',
        key => {
            let mut characters = key.chars();
            let character = characters.next()?;
            if characters.next().is_some() {
                return None;
            }
            if shift {
                character.to_ascii_uppercase()
            } else {
                character
            }
        }
    };
    let mut buffer = [0u8; 4];
    sent.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
    Some(sent)
}

/// Ctrl with a letter or symbol: its control code, after Escape when Alt is held too.
fn control(key: &str, alt: bool) -> Option<Vec<u8>> {
    let code = match key {
        "space" | "@" | "2" => 0,
        "[" | "3" => 0x1b,
        "\\" | "4" => 0x1c,
        "]" | "5" => 0x1d,
        "^" | "6" => 0x1e,
        "_" | "-" | "7" => 0x1f,
        "?" | "8" => 0x7f,
        letter if letter.len() == 1 && letter.as_bytes()[0].is_ascii_lowercase() => {
            letter.as_bytes()[0] - b'a' + 1
        }
        _ => return None,
    };
    Some(if alt { vec![0x1b, code] } else { vec![code] })
}

/// Pasted text as the shell takes it: bracketed when it asked, line ends as carriage returns.
pub(crate) fn paste(text: &str, bracketed: bool) -> Vec<u8> {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if bracketed {
        format!("\x1b[200~{}\x1b[201~", text.replace('\x1b', "")).into_bytes()
    } else {
        text.into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(keys: &str) -> Keystroke {
        Keystroke::parse_with_os(
            keys,
            ely_core::typography::keys::os(ely_core::theme::Platform::current()),
        )
        .expect("a keystroke")
    }

    fn legacy_sent(keys: &str, app_cursor: bool) -> Option<Vec<u8>> {
        let mode = if app_cursor {
            TermMode::APP_CURSOR
        } else {
            TermMode::empty()
        };
        bytes(&parse(keys), mode, Event::Press)
    }

    fn kitty_mode() -> TermMode {
        TermMode::DISAMBIGUATE_ESC_CODES
            | TermMode::REPORT_EVENT_TYPES
            | TermMode::REPORT_ALTERNATE_KEYS
    }

    fn kitty_sent(keys: &str, event: Event) -> Option<Vec<u8>> {
        bytes(&parse(keys), kitty_mode(), event)
    }

    fn typed(keys: &str, character: &str) -> Keystroke {
        let mut keystroke = parse(keys);
        keystroke.key_char = Some(character.to_string());
        keystroke
    }

    #[test]
    fn keys_send_what_xterm_sends() {
        assert_eq!(legacy_sent("enter", false), Some(b"\r".to_vec()));
        assert_eq!(legacy_sent("up", false), Some(b"\x1b[A".to_vec()));
        assert_eq!(
            legacy_sent("up", true),
            Some(b"\x1bOA".to_vec()),
            "application cursor keys"
        );
        assert_eq!(legacy_sent("shift-up", true), Some(b"\x1b[1;2A".to_vec()));
        assert_eq!(legacy_sent("ctrl-c", false), Some(vec![3]));
        assert_eq!(legacy_sent("ctrl-alt-a", false), Some(vec![0x1b, 1]));
        assert_eq!(legacy_sent("ctrl-[", false), Some(b"\x1b".to_vec()));
        assert_eq!(legacy_sent("f5", false), Some(b"\x1b[15~".to_vec()));
        assert_eq!(
            legacy_sent("ctrl-delete", false),
            Some(b"\x1b[3;5~".to_vec())
        );
        assert_eq!(legacy_sent("shift-tab", false), Some(b"\x1b[Z".to_vec()));
    }

    #[test]
    fn option_acts_as_alt() {
        assert_eq!(legacy_sent("alt-b", false), Some(b"\x1bb".to_vec()));
        assert_eq!(legacy_sent("alt-f", false), Some(b"\x1bf".to_vec()));
        assert_eq!(legacy_sent("alt-shift-b", false), Some(b"\x1bB".to_vec()));
        assert_eq!(legacy_sent("alt-1", false), Some(b"\x1b1".to_vec()));
        assert_eq!(legacy_sent("alt-space", false), Some(b"\x1b ".to_vec()));
        assert_eq!(legacy_sent("alt-enter", false), Some(b"\x1b\r".to_vec()));
        assert_eq!(
            legacy_sent("alt-backspace", false),
            Some(b"\x1b\x7f".to_vec())
        );
        let (left, right): (&[u8], &[u8]) = if MACOS {
            (b"\x1bb", b"\x1bf")
        } else {
            (b"\x1b[1;3D", b"\x1b[1;3C")
        };
        assert_eq!(
            legacy_sent("alt-left", false),
            Some(left.to_vec()),
            "word left on macOS, as Ghostty's default; xterm's modified arrow elsewhere"
        );
        assert_eq!(legacy_sent("alt-right", false), Some(right.to_vec()));
        assert_eq!(legacy_sent("alt-up", false), Some(b"\x1b[1;3A".to_vec()));
        assert_eq!(
            legacy_sent("alt-delete", false),
            Some(b"\x1b[3;3~".to_vec())
        );
        assert_eq!(legacy_sent("cmd-c", false), None, "copy stays the app's");
        assert_eq!(
            legacy_sent("cmd-q", false),
            None,
            "quitting stays the app's"
        );
    }

    #[test]
    fn function_arrows_are_plain_arrows() {
        assert_eq!(legacy_sent("fn-left", false), Some(b"\x1b[D".to_vec()));
        assert_eq!(legacy_sent("fn-right", false), Some(b"\x1b[C".to_vec()));
        assert_eq!(
            legacy_sent("fn-up", false),
            Some(b"\x1b[A".to_vec()),
            "fn reaches page up; the shell's history keys stay arrows"
        );
        assert_eq!(legacy_sent("fn-down", false), Some(b"\x1b[B".to_vec()));
    }

    #[test]
    fn command_arrows_edit_by_line() {
        let line = |bytes: &[u8]| MACOS.then(|| bytes.to_vec());
        assert_eq!(legacy_sent("cmd-left", false), line(b"\x01"));
        assert_eq!(legacy_sent("cmd-right", false), line(b"\x05"));
        assert_eq!(legacy_sent("cmd-backspace", false), line(b"\x15"));
        assert_eq!(legacy_sent("cmd-delete", false), line(b"\x0b"));
        assert_eq!(
            bytes(&parse("cmd-left"), kitty_mode(), Event::Press),
            line(b"\x01"),
            "the Super key stays the system's off macOS"
        );
    }

    #[test]
    fn a_held_key_repeats_without_the_protocol() {
        let held = |keys| bytes(&parse(keys), TermMode::empty(), Event::Repeat);
        assert_eq!(held("backspace"), Some(b"\x7f".to_vec()));
        assert_eq!(held("left"), Some(b"\x1b[D".to_vec()));
        assert_eq!(
            bytes(&parse("backspace"), TermMode::empty(), Event::Release),
            None,
            "no release without the protocol"
        );
    }

    #[test]
    fn a_shifted_symbol_reports_the_character_it_types() {
        assert_eq!(
            bytes(&typed("ctrl-shift-=", "+"), kitty_mode(), Event::Press),
            Some(b"\x1b[61:43;6u".to_vec())
        );
        assert_eq!(
            bytes(&parse("ctrl-shift-a"), kitty_mode(), Event::Press),
            Some(b"\x1b[97:65;6u".to_vec()),
            "a letter typing nothing still names its capital"
        );
    }

    #[test]
    fn a_symbol_whose_shift_the_platform_consumed_goes_without_its_alternate() {
        // gpui turns Ctrl+Shift+= into key "+" with Shift cleared on every platform.
        assert_eq!(
            bytes(&typed("ctrl-+", "+"), kitty_mode(), Event::Press),
            Some(b"\x1b[43;5u".to_vec())
        );
    }

    #[test]
    fn app_shortcuts_and_typed_text_stay_out() {
        assert_eq!(legacy_sent("a", false), None, "text input types letters");
        assert_eq!(legacy_sent("ctrl-1", false), None);
    }

    #[test]
    fn negotiated_protocol_disambiguates_modified_keys() {
        assert_eq!(
            kitty_sent("shift-enter", Event::Press),
            Some(b"\x1b[13;2u".to_vec()),
            "the newline pi and omp look for"
        );
        assert_eq!(
            kitty_sent("ctrl-enter", Event::Press),
            Some(b"\x1b[13;5u".to_vec())
        );
        assert_eq!(
            kitty_sent("alt-enter", Event::Press),
            Some(b"\x1b[13;3u".to_vec())
        );
        assert_eq!(
            kitty_sent("ctrl-shift-i", Event::Press),
            Some(b"\x1b[105:73;6u".to_vec()),
            "not tab, and the shifted key beside it"
        );
        assert_eq!(
            kitty_sent("ctrl-a", Event::Press),
            Some(b"\x1b[97;5u".to_vec())
        );
        assert_eq!(
            kitty_sent("alt-b", Event::Press),
            Some(b"\x1b[98;3u".to_vec())
        );
        assert_eq!(
            kitty_sent("ctrl-space", Event::Press),
            Some(b"\x1b[32;5u".to_vec())
        );
        assert_eq!(
            kitty_sent("escape", Event::Press),
            Some(b"\x1b[27u".to_vec())
        );
        assert_eq!(
            kitty_sent("alt-[", Event::Press),
            Some(b"\x1b[91;3u".to_vec())
        );
    }

    #[test]
    fn negotiated_protocol_keeps_plain_typing_and_exceptions() {
        assert_eq!(
            kitty_sent("a", Event::Press),
            None,
            "text input still types letters"
        );
        assert_eq!(
            kitty_sent("shift-a", Event::Press),
            None,
            "shifted text is still text"
        );
        assert_eq!(
            kitty_sent("enter", Event::Press),
            Some(b"\r".to_vec()),
            "a bare Enter keeps the legacy byte"
        );
        assert_eq!(kitty_sent("tab", Event::Press), Some(b"\t".to_vec()));
        assert_eq!(
            kitty_sent("backspace", Event::Press),
            Some(b"\x7f".to_vec())
        );
        assert_eq!(
            kitty_sent("shift-tab", Event::Press),
            Some(b"\x1b[9;2u".to_vec())
        );
        assert_eq!(
            kitty_sent("ctrl-tab", Event::Press),
            Some(b"\x1b[9;5u".to_vec())
        );
        assert_eq!(
            kitty_sent("shift-backspace", Event::Press),
            Some(b"\x1b[127;2u".to_vec())
        );
    }

    #[test]
    fn negotiated_protocol_encodes_functional_keys() {
        assert_eq!(kitty_sent("up", Event::Press), Some(b"\x1b[A".to_vec()));
        assert_eq!(
            kitty_sent("shift-up", Event::Press),
            Some(b"\x1b[1;2A".to_vec())
        );
        assert_eq!(
            kitty_sent("ctrl-home", Event::Press),
            Some(b"\x1b[1;5H".to_vec())
        );
        assert_eq!(
            kitty_sent("pageup", Event::Press),
            Some(b"\x1b[5~".to_vec())
        );
        assert_eq!(
            kitty_sent("shift-pageup", Event::Press),
            Some(b"\x1b[5;2~".to_vec())
        );
        assert_eq!(kitty_sent("f1", Event::Press), Some(b"\x1b[P".to_vec()));
        assert_eq!(kitty_sent("f3", Event::Press), Some(b"\x1b[13~".to_vec()));
        assert_eq!(
            kitty_sent("ctrl-f5", Event::Press),
            Some(b"\x1b[15;5~".to_vec())
        );
    }

    #[test]
    fn negotiated_protocol_reports_events_only_when_asked() {
        assert_eq!(
            kitty_sent("up", Event::Release),
            Some(b"\x1b[1;1:3A".to_vec())
        );
        assert_eq!(
            kitty_sent("ctrl-a", Event::Repeat),
            Some(b"\x1b[97;5:2u".to_vec())
        );
        assert_eq!(
            kitty_sent("shift-enter", Event::Release),
            None,
            "enter release waits for all-keys reporting"
        );
        assert_eq!(
            kitty_sent("a", Event::Release),
            None,
            "text keys have no release"
        );
        let no_events = TermMode::DISAMBIGUATE_ESC_CODES;
        assert_eq!(bytes(&parse("ctrl-a"), no_events, Event::Release), None);
        assert_eq!(
            bytes(&parse("ctrl-a"), no_events, Event::Repeat),
            Some(b"\x1b[97;5u".to_vec()),
            "a repeat looks like a press"
        );
    }

    #[test]
    fn enter_tab_and_backspace_repeat_under_event_types() {
        let flags = TermMode::DISAMBIGUATE_ESC_CODES | TermMode::REPORT_EVENT_TYPES;
        for (key, byte) in [("enter", b"\r"), ("tab", b"\t"), ("backspace", b"\x7f")] {
            let sent = |event| bytes(&parse(key), flags, event);
            assert_eq!(sent(Event::Press), Some(byte.to_vec()), "{key} pressed");
            assert_eq!(sent(Event::Repeat), Some(byte.to_vec()), "{key} held");
            assert_eq!(sent(Event::Release), None, "{key} released");
        }
        assert_eq!(
            bytes(&parse("shift-enter"), flags, Event::Repeat),
            Some(b"\x1b[13;2:2u".to_vec()),
            "a modified one repeats as a key"
        );
    }

    #[test]
    fn all_keys_reporting_sends_text_keys_as_escape_codes() {
        let all = TermMode::DISAMBIGUATE_ESC_CODES
            | TermMode::REPORT_EVENT_TYPES
            | TermMode::REPORT_ALTERNATE_KEYS
            | TermMode::REPORT_ALL_KEYS_AS_ESC
            | TermMode::REPORT_ASSOCIATED_TEXT;
        let sent = |keys: &str, character: &str, event| bytes(&typed(keys, character), all, event);
        assert_eq!(sent("a", "a", Event::Press), Some(b"\x1b[97;;97u".to_vec()));
        assert_eq!(
            sent("shift-a", "A", Event::Press),
            Some(b"\x1b[97:65;2;65u".to_vec())
        );
        assert_eq!(
            sent("enter", "\n", Event::Press),
            Some(b"\x1b[13u".to_vec()),
            "no control code as text"
        );
        assert_eq!(
            sent("a", "a", Event::Release),
            Some(b"\x1b[97;1:3u".to_vec())
        );
        assert_eq!(
            sent("space", " ", Event::Press),
            Some(b"\x1b[32;;32u".to_vec())
        );
    }

    #[test]
    fn pastes_bracket_when_asked() {
        assert_eq!(paste("a\nb", false), b"a\rb".to_vec());
        assert_eq!(
            paste("a\x1b[201~b", true),
            b"\x1b[200~a[201~b\x1b[201~".to_vec()
        );
    }
}
