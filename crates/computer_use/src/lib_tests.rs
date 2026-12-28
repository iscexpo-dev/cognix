use super::{Action, Key, Platform, ScrollDirection, ScrollDistance};

#[test]
fn test_platform_variants() {
    let _mac = Platform::Mac;
    let _windows = Platform::Windows;
    let _linux_x11 = Platform::LinuxX11;
    let _linux_wayland = Platform::LinuxWayland;
}

#[test]
fn test_platform_debug() {
    assert_eq!(format!("{:?}", Platform::Mac), "Mac");
    assert_eq!(format!("{:?}", Platform::Windows), "Windows");
    assert_eq!(format!("{:?}", Platform::LinuxX11), "LinuxX11");
    assert_eq!(format!("{:?}", Platform::LinuxWayland), "LinuxWayland");
}

#[test]
fn test_key_keycode() {
    let key = Key::Keycode(65);
    match key {
        Key::Keycode(code) => assert_eq!(code, 65),
        _ => panic!("Expected Keycode variant"),
    }
}

#[test]
fn test_key_char() {
    let key = Key::Char('a');
    match key {
        Key::Char(c) => assert_eq!(c, 'a'),
        _ => panic!("Expected Char variant"),
    }
}

#[test]
fn test_action_wait() {
    let action = Action::Wait(std::time::Duration::from_secs(1));
    match action {
        Action::Wait(duration) => assert_eq!(duration, std::time::Duration::from_secs(1)),
        _ => panic!("Expected Wait variant"),
    }
}

#[test]
fn test_action_keydown_keyup() {
    let action = Action::KeyDown {
        key: Key::Char('a'),
    };
    match action {
        Action::KeyDown { key } => match key {
            Key::Char(c) => assert_eq!(c, 'a'),
            _ => panic!("Expected Char key"),
        },
        _ => panic!("Expected KeyDown variant"),
    }

    let action = Action::KeyUp {
        key: Key::Keycode(13),
    };
    match action {
        Action::KeyUp { key } => match key {
            Key::Keycode(code) => assert_eq!(code, 13),
            _ => panic!("Expected Keycode key"),
        },
        _ => panic!("Expected KeyUp variant"),
    }
}

#[test]
fn test_action_typetext() {
    let action = Action::TypeText {
        text: "hello world".to_string(),
    };
    match action {
        Action::TypeText { text } => assert_eq!(text, "hello world"),
        _ => panic!("Expected TypeText variant"),
    }
}

#[test]
fn test_scroll_direction_variants() {
    assert_eq!(format!("{:?}", ScrollDirection::Up), "Up");
    assert_eq!(format!("{:?}", ScrollDirection::Down), "Down");
    assert_eq!(format!("{:?}", ScrollDirection::Left), "Left");
    assert_eq!(format!("{:?}", ScrollDirection::Right), "Right");
}

#[test]
fn test_scroll_distance_pixels() {
    let dist = ScrollDistance::Pixels(100);
    match dist {
        ScrollDistance::Pixels(pixels) => assert_eq!(pixels, 100),
        _ => panic!("Expected Pixels variant"),
    }
}

#[test]
fn test_scroll_distance_clicks() {
    let dist = ScrollDistance::Clicks(5);
    match dist {
        ScrollDistance::Clicks(clicks) => assert_eq!(clicks, 5),
        _ => panic!("Expected Clicks variant"),
    }
}

#[test]
fn test_partial_eq_platform() {
    assert_eq!(Platform::Mac, Platform::Mac);
    assert_ne!(Platform::Mac, Platform::Windows);
}

#[test]
fn test_partial_eq_key() {
    assert_eq!(Key::Char('a'), Key::Char('a'));
    assert_ne!(Key::Char('a'), Key::Char('b'));
    assert_eq!(Key::Keycode(42), Key::Keycode(42));
}

#[test]
fn test_clone_key() {
    let key = Key::Char('x');
    let cloned = key.clone();
    assert_eq!(key, cloned);
}

#[test]
fn test_copy_platform() {
    let p = Platform::Mac;
    let copied = p; // Copy, not move
    assert_eq!(copied, Platform::Mac);
    assert_eq!(p, Platform::Mac);
}
