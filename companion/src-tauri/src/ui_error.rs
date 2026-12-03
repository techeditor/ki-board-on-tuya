//! Error codes for errors the UI shows to the user.
//!
//! A command error is either prose (old) or a code the frontend translates
//! (`src/app/errorCodes.ts`): `code` or `code:detail`, where `code` is
//! lower snake case. The detail is raw text (an OS error, an endpoint) shown
//! next to the translated sentence. English prose that only goes to the log
//! stays English.

/// `code` or `code:detail`.
pub fn with_detail(code: &str, detail: &str) -> String {
    format!("{code}:{detail}")
}

/// True when `text` already is `code` or `code:detail` (no spaces before the colon).
pub fn is_code(text: &str) -> bool {
    let head = text.split(':').next().unwrap_or("");
    !head.is_empty()
        && head.starts_with(|c: char| c.is_ascii_lowercase())
        && head.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Keep an error that already is a code; otherwise turn the prose into
/// `fallback:prose`, so the UI shows a translated sentence plus the original detail.
pub fn coded(fallback: &str, err: String) -> String {
    if is_code(&err) {
        err
    } else {
        with_detail(fallback, &err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_recognized_and_prose_is_not() {
        assert!(is_code("ble_not_paired"));
        assert!(is_code("usb_connect_failed:Access denied (os error 5)"));
        assert!(!is_code("open serial port failed: Access denied"));
        assert!(!is_code("device is not connected"));
        assert!(!is_code(""));
        assert!(!is_code(":detail"));
    }

    #[test]
    fn prose_gets_the_fallback_code_and_codes_stay() {
        assert_eq!(coded("ble_connect_failed", "connect failed: timeout".into()), "ble_connect_failed:connect failed: timeout");
        assert_eq!(coded("ble_connect_failed", "ble_device_not_found".into()), "ble_device_not_found");
        assert_eq!(with_detail("already_connected_usb", "COM3"), "already_connected_usb:COM3");
    }
}
