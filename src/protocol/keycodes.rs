// See: https://github.com/qmk/qmk_firmware/blob/master/quantum/keycodes.h

// TODO: Generate from vendored copy of QMK keycode spec
static KEYCODES: &[(u16, &str)] = &[
    (0x00, ""),
    (0x01, "▽"),
    (0x04, "A"),
    (0x05, "B"),
    (0x06, "C"),
    (0x07, "D"),
    (0x08, "E"),
    (0x09, "F"),
    (0x0A, "G"),
    (0x0B, "H"),
    (0x0C, "I"),
    (0x0D, "J"),
    (0x0E, "K"),
    (0x0F, "L"),
    (0x10, "M"),
    (0x11, "N"),
    (0x12, "O"),
    (0x13, "P"),
    (0x14, "Q"),
    (0x15, "R"),
    (0x16, "S"),
    (0x17, "T"),
    (0x18, "U"),
    (0x19, "V"),
    (0x1A, "W"),
    (0x1B, "X"),
    (0x1C, "Y"),
    (0x1D, "Z"),
    (0x1E, "1"),
    (0x1F, "2"),
    (0x20, "3"),
    (0x21, "4"),
    (0x22, "5"),
    (0x23, "6"),
    (0x24, "7"),
    (0x25, "8"),
    (0x26, "9"),
    (0x27, "0"),
    (0x28, "Enter"),
    (0x29, "Esc"),
    (0x2A, "Bksp"),
    (0x2B, "Tab"),
    (0x2C, "Space"),
    (0x2D, "-"),
    (0x2E, "="),
    (0x2F, "["),
    (0x30, "]"),
    (0x31, "\\"),
    (0x32, "#"),
    (0x33, ";"),
    (0x34, "'"),
    (0x35, "`"),
    (0x36, ","),
    (0x37, "."),
    (0x38, "/"),
    (0x39, "Caps"),
    (0x3A, "F1"),
    (0x3B, "F2"),
    (0x3C, "F3"),
    (0x3D, "F4"),
    (0x3E, "F5"),
    (0x3F, "F6"),
    (0x40, "F7"),
    (0x41, "F8"),
    (0x42, "F9"),
    (0x43, "F10"),
    (0x44, "F11"),
    (0x45, "F12"),
    (0x46, "PrtSc"),
    (0x47, "ScrLk"),
    (0x48, "Pause"),
    (0x49, "Ins"),
    (0x4A, "Home"),
    (0x4B, "PgUp"),
    (0x4C, "Del"),
    (0x4D, "End"),
    (0x4E, "PgDn"),
    (0x4F, "Right"),
    (0x50, "Left"),
    (0x51, "Down"),
    (0x52, "Up"),
    (0xE0, "LCtl"),
    (0xE1, "LSft"),
    (0xE2, "LAlt"),
    (0xE3, "LGui"),
    (0xE4, "RCtl"),
    (0xE5, "RSft"),
    (0xE6, "RAlt"),
    (0xE7, "RGui"),
];

// Decode: keycode -> display label, fallback to 0x____ hex label
pub fn name(code: u16) -> String {
    KEYCODES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, label)| label.to_string())
        .unwrap_or_else(|| format!("0x{code:04X}"))
}

// Encode: display label -> keycode
pub fn code(label: &str) -> Option<u16> {
    KEYCODES
        .iter()
        .find(|(_, l)| *l == label)
        .map(|(c, _)| *c)
        .or_else(|| {
            label
                .strip_prefix("0x")
                .and_then(|hex| u16::from_str_radix(hex, 16).ok())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_and_code_round_trip() {
        assert_eq!(name(0x04), "A");
        assert_eq!(code("A"), Some(0x04));
        assert_eq!(code("RSft"), Some(0xE5));
    }

    #[test]
    fn unknown_code_uses_hex_and_round_trips() {
        assert_eq!(name(0x1234), "0x1234");
        assert_eq!(code("0x1234"), Some(0x1234));
    }

    #[test]
    fn unrecognized_label_is_none() {
        assert_eq!(code("nonsense"), None);
    }
}
