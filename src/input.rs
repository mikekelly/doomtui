use ftui::KeyCode;

// Doom key constants from doomkeys.h
const KEY_RIGHTARROW: u8 = 0xae;
const KEY_LEFTARROW: u8 = 0xac;
const KEY_UPARROW: u8 = 0xad;
const KEY_DOWNARROW: u8 = 0xaf;
const KEY_STRAFE_L: u8 = 0xa0;
const KEY_STRAFE_R: u8 = 0xa1;
const KEY_USE: u8 = 0xa2;
const KEY_FIRE: u8 = 0xa3;
const KEY_ESCAPE: u8 = 27;
const KEY_ENTER: u8 = 13;
const KEY_TAB: u8 = 9;
const KEY_RSHIFT: u8 = 0x80 + 0x36;
const KEY_RCTRL: u8 = 0x80 + 0x1d;
const KEY_RALT: u8 = 0x80 + 0x38;
const KEY_BACKSPACE: u8 = 0x7f;
const KEY_EQUALS: u8 = 0x3d;
const KEY_MINUS: u8 = 0x2d;

pub fn map_key(code: &KeyCode) -> Option<u8> {
    match code {
        KeyCode::Up => Some(KEY_UPARROW),
        KeyCode::Down => Some(KEY_DOWNARROW),
        KeyCode::Left => Some(KEY_LEFTARROW),
        KeyCode::Right => Some(KEY_RIGHTARROW),
        KeyCode::Enter => Some(KEY_ENTER),
        KeyCode::Escape => Some(KEY_ESCAPE),
        KeyCode::Tab => Some(KEY_TAB),
        KeyCode::Backspace => Some(KEY_BACKSPACE),

        // WASD movement
        KeyCode::Char('w') => Some(KEY_UPARROW),
        KeyCode::Char('s') => Some(KEY_DOWNARROW),
        KeyCode::Char('a') => Some(KEY_STRAFE_L),
        KeyCode::Char('d') => Some(KEY_STRAFE_R),

        // Action keys
        KeyCode::Char(' ') => Some(KEY_USE),
        KeyCode::Char('f') | KeyCode::Char('i') => Some(KEY_FIRE),
        KeyCode::Char('e') => Some(KEY_USE),

        // Modifiers as standalone keys
        KeyCode::Char('`') => Some(KEY_RALT),

        // +/- keys
        KeyCode::Char('=') | KeyCode::Char('+') => Some(KEY_EQUALS),
        KeyCode::Char('-') => Some(KEY_MINUS),

        // F-keys
        KeyCode::F(1) => Some(0x80 + 0x3b),
        KeyCode::F(2) => Some(0x80 + 0x3c),
        KeyCode::F(3) => Some(0x80 + 0x3d),
        KeyCode::F(4) => Some(0x80 + 0x3e),
        KeyCode::F(5) => Some(0x80 + 0x3f),
        KeyCode::F(6) => Some(0x80 + 0x40),
        KeyCode::F(7) => Some(0x80 + 0x41),
        KeyCode::F(8) => Some(0x80 + 0x42),
        KeyCode::F(9) => Some(0x80 + 0x43),
        KeyCode::F(10) => Some(0x80 + 0x44),
        KeyCode::F(11) => Some(0x80 + 0x57),
        KeyCode::F(12) => Some(0x80 + 0x58),

        // y/n for confirmation prompts
        KeyCode::Char('y') => Some(b'y'),
        KeyCode::Char('n') => Some(b'n'),

        // Number keys (for weapon selection)
        KeyCode::Char(c @ '0'..='9') => Some(*c as u8),

        _ => None,
    }
}

/// Map modifier flags to Doom key events.
/// Returns a list of (doom_keycode, is_now_pressed) for modifier changes.
pub fn modifier_keys(
    shift: bool,
    ctrl: bool,
    alt: bool,
) -> impl Iterator<Item = (u8, bool)> {
    [
        (KEY_RSHIFT, shift),
        (KEY_RCTRL, ctrl),
        (KEY_RALT, alt),
    ]
    .into_iter()
}
