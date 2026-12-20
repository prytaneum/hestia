const FROM_ESCAPE: &str = "escape 1 2 3 4 5 6 7 8 9 0 minus equal backspace tab \
    q w e r t y u i o p left.bracket right.bracket enter left.control \
    a s d f g h j k l semicolon apostrophe grave.accent left.shift backslash \
    z x c v b n m comma period slash right.shift keypad.multiply left.alt space caps.lock \
    f1 f2 f3 f4 f5 f6 f7 f8 f9 f10 num.lock scroll.lock \
    keypad.7 keypad.8 keypad.9 keypad.subtract keypad.4 keypad.5 keypad.6 keypad.add \
    keypad.1 keypad.2 keypad.3 keypad.0 keypad.decimal";

const REST: &[(i32, &str)] = &[
    (0, "unknown"),
    (87, "f11"),
    (88, "f12"),
    (100, "f13"),
    (101, "f14"),
    (102, "f15"),
    (141, "keypad.equal"),
    (156, "keypad.enter"),
    (157, "right.control"),
    (181, "keypad.divide"),
    (183, "print.screen"),
    (184, "right.alt"),
    (197, "pause"),
    (199, "home"),
    (200, "up"),
    (201, "page.up"),
    (203, "left"),
    (205, "right"),
    (207, "end"),
    (208, "down"),
    (209, "page.down"),
    (210, "insert"),
    (211, "delete"),
    (219, "left.win"),
    (220, "right.win"),
];

const FIRST_MOUSE_BUTTON: i32 = -100;
const NAMED_MOUSE_BUTTONS: &[&str] = &["left", "right", "middle"];
const KEYBOARD: &str = "key.keyboard.";
const MOUSE: &str = "key.mouse.";

fn keyboard() -> impl Iterator<Item = (i32, &'static str)> {
    (1..)
        .zip(FROM_ESCAPE.split_whitespace())
        .chain(REST.iter().copied())
}

pub fn name(code: i32) -> Option<String> {
    if code < 0 {
        let button = usize::try_from(code - FIRST_MOUSE_BUTTON).ok()?;
        return Some(NAMED_MOUSE_BUTTONS.get(button).map_or_else(
            || format!("{MOUSE}{}", button + 1),
            |name| format!("{MOUSE}{name}"),
        ));
    }
    keyboard()
        .find(|(known, _)| *known == code)
        .map(|(_, name)| format!("{KEYBOARD}{name}"))
}

pub fn code(name: &str) -> Option<i32> {
    if let Some(button) = name.strip_prefix(MOUSE) {
        let index = match NAMED_MOUSE_BUTTONS
            .iter()
            .position(|named| *named == button)
        {
            Some(index) => i32::try_from(index).ok()?,
            None => button.parse::<i32>().ok()? - 1,
        };
        return Some(FIRST_MOUSE_BUTTON + index);
    }
    let name = name.strip_prefix(KEYBOARD)?;
    keyboard()
        .find(|(_, known)| *known == name)
        .map(|(code, _)| code)
}
