//! macOS key injection, pure part (M2): the key-code table, modifier flags,
//! text chunking and the checks on who may receive keys. No OS calls, so it
//! compiles and is tested on every host; the CGEvent backend in
//! `kirocrew_control` (macOS only) turns these values into events.
//!
//! Key codes are the physical `kVK_ANSI_*` / `kVK_*` codes from
//! `HIToolbox/Events.h`, like the Windows backend's scan codes, because Kiro
//! Crew dispatches most shortcuts by `KeyboardEvent.code`. The shortcut map is
//! the one Kiro Crew 0.13.1 registers on macOS: jump to chat `⌃N`, switch
//! instance `⌘N`, command bar `⌘K` (migration plan §3.1).

use super::Chord;

/// `CGEventFlags` bits (`kCGEventFlagMask*`), as plain numbers.
pub const FLAG_SHIFT: u64 = 0x0002_0000;
pub const FLAG_CONTROL: u64 = 0x0004_0000;
pub const FLAG_OPTION: u64 = 0x0008_0000;
pub const FLAG_COMMAND: u64 = 0x0010_0000;

pub const KEY_A: u16 = 0x00;
pub const KEY_N: u16 = 0x2D;
pub const KEY_K: u16 = 0x28;
pub const KEY_RETURN: u16 = 0x24;
pub const KEY_ESCAPE: u16 = 0x35;
pub const KEY_DELETE: u16 = 0x33; // the Backspace key
pub const KEY_LEFT: u16 = 0x7B;
pub const KEY_RIGHT: u16 = 0x7C;
pub const KEY_DOWN: u16 = 0x7D;
pub const KEY_UP: u16 = 0x7E;

/// One key tap: key down then key up with `flags` held. Modifiers travel as
/// event flags, so no separate modifier key events are posted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyTap {
    pub code: u16,
    pub flags: u64,
}

const fn tap(code: u16, flags: u64) -> KeyTap {
    KeyTap { code, flags }
}

/// `kVK_ANSI_1` ..= `kVK_ANSI_9` (the codes are not sequential).
fn digit_code(n: u8) -> Option<u16> {
    Some(match n {
        1 => 0x12,
        2 => 0x13,
        3 => 0x14,
        4 => 0x15,
        5 => 0x17,
        6 => 0x16,
        7 => 0x1A,
        8 => 0x1C,
        9 => 0x19,
        _ => return None,
    })
}

/// The taps that make up `chord`, in order. Numbers outside 1..=9 are an
/// error, never a clamp, so a bad value injects nothing.
pub fn chord_taps(chord: Chord) -> Result<Vec<KeyTap>, String> {
    Ok(match chord {
        Chord::Enter => vec![tap(KEY_RETURN, 0)],
        Chord::Esc => vec![tap(KEY_ESCAPE, 0)],
        Chord::Up => vec![tap(KEY_UP, 0)],
        Chord::Down => vec![tap(KEY_DOWN, 0)],
        Chord::Left => vec![tap(KEY_LEFT, 0)],
        Chord::Right => vec![tap(KEY_RIGHT, 0)],
        Chord::Backspace => vec![tap(KEY_DELETE, 0)],
        // Windows sends Ctrl+Backspace; the macOS idiom is Option+Delete.
        Chord::DeleteWord => vec![tap(KEY_DELETE, FLAG_OPTION)],
        // Windows sends Ctrl+A; on macOS Ctrl+A is "line start", so use Cmd+A.
        Chord::ClearInput => vec![tap(KEY_A, FLAG_COMMAND), tap(KEY_DELETE, 0)],
        Chord::CtrlK => vec![tap(KEY_K, FLAG_COMMAND)],
        Chord::JumpChat(n) => {
            vec![tap(digit_code(n).ok_or_else(|| format!("JumpChat({n}) out of range 1..=9"))?, FLAG_CONTROL)]
        }
        Chord::SwitchInstance(n) => {
            vec![tap(digit_code(n).ok_or_else(|| format!("SwitchInstance({n}) out of range 1..=9"))?, FLAG_COMMAND)]
        }
        Chord::PrevChat => vec![tap(KEY_LEFT, FLAG_OPTION)],
        Chord::NextChat => vec![tap(KEY_RIGHT, FLAG_OPTION)],
        Chord::FocusInput => vec![tap(KEY_RETURN, FLAG_OPTION)],
        Chord::NewChat => vec![tap(KEY_N, FLAG_OPTION | FLAG_SHIFT)],
    })
}

/// The command-bar sequence's first step is `Chord::CtrlK`; Enter after the
/// typed text is `Chord::Enter`. Kept here so both come from one table.
pub fn command_bar_open() -> KeyTap {
    tap(KEY_K, FLAG_COMMAND)
}

/// Most UTF-16 units posted in one keyboard event (migration plan §3.1).
pub const MAX_UNITS_PER_EVENT: usize = 20;

/// Split `text` into UTF-16 chunks of at most [`MAX_UNITS_PER_EVENT`] units,
/// never between the two halves of a surrogate pair. Fails on a control
/// character (an Enter, Tab or Esc typed as text would act as a key), so the
/// Windows-side caller's sanitising is not the only line of defence.
pub fn text_chunks(text: &str) -> Result<Vec<Vec<u16>>, String> {
    if text.chars().any(char::is_control) {
        return Err("control: text holds a control character (nothing injected)".to_string());
    }
    let mut chunks: Vec<Vec<u16>> = Vec::new();
    let mut cur: Vec<u16> = Vec::new();
    let mut buf = [0u16; 2];
    for c in text.chars() {
        let units = c.encode_utf16(&mut buf);
        if cur.len() + units.len() > MAX_UNITS_PER_EVENT {
            chunks.push(std::mem::take(&mut cur));
        }
        cur.extend_from_slice(units);
    }
    if !cur.is_empty() {
        chunks.push(cur);
    }
    Ok(chunks)
}

/// Bundle identifiers of the Kiro Crew desktop app that may receive keys
/// (CP-02, the macOS counterpart of `ALLOWED_CREW_PROCESSES`).
pub const ALLOWED_CREW_BUNDLE_IDS: &[&str] = &["com.amazon.kiro.crew"];

/// The app folder name Kiro Crew installs under `/Applications` or
/// `~/Applications`.
pub const CREW_APP_DIR: &str = "KiroCrew.app";

pub fn is_allowed_crew_bundle_id(id: &str) -> bool {
    ALLOWED_CREW_BUNDLE_IDS.contains(&id)
}

/// Whether the (already canonicalised) bundle path is the installed Kiro Crew
/// app: `/Applications/KiroCrew.app` or `<home>/Applications/KiroCrew.app`.
/// A copy anywhere else (Downloads, /tmp, a mounted disk image) is refused,
/// because a bundle id alone is attacker-controllable.
pub fn is_allowed_crew_app_path(path: &str, home: Option<&str>) -> bool {
    if path == format!("/Applications/{CREW_APP_DIR}") {
        return true;
    }
    match home {
        Some(h) if h.starts_with('/') && !h.is_empty() => {
            path == format!("{}/Applications/{CREW_APP_DIR}", h.trim_end_matches('/'))
        }
        _ => false,
    }
}

/// Shown when Accessibility is off. Free of the word "window" so the LCD
/// mapping can tell it from a focus failure.
pub const ERR_ACCESSIBILITY: &str =
    "control: Accessibility permission is off for Ki-board Companion (nothing injected)";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_keys_have_no_modifiers() {
        assert_eq!(chord_taps(Chord::Enter).unwrap(), vec![tap(0x24, 0)]);
        assert_eq!(chord_taps(Chord::Esc).unwrap(), vec![tap(0x35, 0)]);
        assert_eq!(chord_taps(Chord::Backspace).unwrap(), vec![tap(0x33, 0)]);
        assert_eq!(chord_taps(Chord::Up).unwrap(), vec![tap(0x7E, 0)]);
        assert_eq!(chord_taps(Chord::Down).unwrap(), vec![tap(0x7D, 0)]);
        assert_eq!(chord_taps(Chord::Left).unwrap(), vec![tap(0x7B, 0)]);
        assert_eq!(chord_taps(Chord::Right).unwrap(), vec![tap(0x7C, 0)]);
    }

    #[test]
    fn crew_shortcuts_use_the_macos_modifiers() {
        // jump = Ctrl+N, instance = Cmd+N, command bar = Cmd+K (Crew 0.13.1)
        assert_eq!(chord_taps(Chord::JumpChat(1)).unwrap(), vec![tap(0x12, FLAG_CONTROL)]);
        assert_eq!(chord_taps(Chord::SwitchInstance(2)).unwrap(), vec![tap(0x13, FLAG_COMMAND)]);
        assert_eq!(chord_taps(Chord::CtrlK).unwrap(), vec![tap(0x28, FLAG_COMMAND)]);
        assert_eq!(command_bar_open(), tap(0x28, FLAG_COMMAND));
        assert_eq!(chord_taps(Chord::NewChat).unwrap(), vec![tap(0x2D, FLAG_OPTION | FLAG_SHIFT)]);
        assert_eq!(chord_taps(Chord::PrevChat).unwrap(), vec![tap(0x7B, FLAG_OPTION)]);
        assert_eq!(chord_taps(Chord::NextChat).unwrap(), vec![tap(0x7C, FLAG_OPTION)]);
        assert_eq!(chord_taps(Chord::FocusInput).unwrap(), vec![tap(0x24, FLAG_OPTION)]);
    }

    #[test]
    fn editing_chords_follow_the_macos_idiom() {
        assert_eq!(chord_taps(Chord::DeleteWord).unwrap(), vec![tap(0x33, FLAG_OPTION)]);
        // Cmd+A then Delete; never Ctrl+A (line start on macOS)
        assert_eq!(
            chord_taps(Chord::ClearInput).unwrap(),
            vec![tap(0x00, FLAG_COMMAND), tap(0x33, 0)]
        );
    }

    #[test]
    fn digit_codes_cover_one_to_nine_and_nothing_else() {
        let codes: Vec<u16> =
            (1..=9).map(|n| chord_taps(Chord::JumpChat(n)).unwrap()[0].code).collect();
        assert_eq!(codes, vec![0x12, 0x13, 0x14, 0x15, 0x17, 0x16, 0x1A, 0x1C, 0x19]);
        for bad in [0u8, 10, 255] {
            assert!(chord_taps(Chord::JumpChat(bad)).is_err());
            assert!(chord_taps(Chord::SwitchInstance(bad)).is_err());
        }
    }

    #[test]
    fn every_chord_the_router_can_make_maps() {
        for c in crate::kirocrew_control::SHORTCUT_CHORDS {
            assert!(!chord_taps(c).unwrap().is_empty(), "{c:?}");
        }
    }

    #[test]
    fn text_is_chunked_by_utf16_units() {
        assert_eq!(text_chunks("").unwrap(), Vec::<Vec<u16>>::new());
        let s: String = "a".repeat(45);
        let sizes: Vec<usize> = text_chunks(&s).unwrap().iter().map(Vec::len).collect();
        assert_eq!(sizes, vec![20, 20, 5]);
    }

    #[test]
    fn surrogate_pairs_are_never_split() {
        // 19 units, then a 2-unit emoji: it must start the next chunk.
        let s = format!("{}😀", "a".repeat(19));
        let chunks = text_chunks(&s).unwrap();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].len(), 19);
        assert_eq!(String::from_utf16(&chunks[1]).unwrap(), "😀");
        for chunk in text_chunks(&"😀".repeat(30)).unwrap() {
            assert!(chunk.len() <= MAX_UNITS_PER_EVENT);
            assert!(String::from_utf16(&chunk).is_ok(), "chunk split a pair");
        }
    }

    #[test]
    fn chinese_text_round_trips() {
        let s = "请把这段话发给 Kiro Crew，不要提交";
        let joined: Vec<u16> = text_chunks(s).unwrap().concat();
        assert_eq!(String::from_utf16(&joined).unwrap(), s);
    }

    #[test]
    fn control_characters_in_text_fail_closed() {
        for bad in ["a\nb", "a\rb", "a\tb", "a\u{1b}b", "\u{7f}"] {
            assert!(text_chunks(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn only_the_installed_crew_app_may_receive_keys() {
        assert!(is_allowed_crew_bundle_id("com.amazon.kiro.crew"));
        assert!(!is_allowed_crew_bundle_id("com.amazon.kiro.crew.evil"));
        assert!(!is_allowed_crew_bundle_id("com.google.Chrome"));
        assert!(is_allowed_crew_app_path("/Applications/KiroCrew.app", None));
        assert!(is_allowed_crew_app_path("/Users/u/Applications/KiroCrew.app", Some("/Users/u")));
        assert!(is_allowed_crew_app_path("/Users/u/Applications/KiroCrew.app", Some("/Users/u/")));
        for bad in [
            "/Users/u/Downloads/KiroCrew.app",
            "/tmp/KiroCrew.app",
            "/Volumes/Kiro Crew/KiroCrew.app",
            "/Applications/KiroCrew.app/Contents/MacOS/KiroCrew",
            "/Applications/Other.app",
            "/Users/other/Applications/KiroCrew.app",
        ] {
            assert!(!is_allowed_crew_app_path(bad, Some("/Users/u")), "{bad}");
        }
        // A relative or empty HOME never allows the per-user location.
        assert!(!is_allowed_crew_app_path("Applications/KiroCrew.app", Some("")));
        assert!(!is_allowed_crew_app_path("/Users/u/Applications/KiroCrew.app", None));
    }

    #[test]
    fn accessibility_error_is_not_mistaken_for_a_focus_failure() {
        assert!(!ERR_ACCESSIBILITY.contains("window"));
        assert!(ERR_ACCESSIBILITY.contains("Accessibility"));
    }
}
