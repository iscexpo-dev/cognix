use cognixui_core::event::KeyState;

use super::{StartListeningError, VoiceInputToggledFrom, VoiceSessionResult};

#[test]
fn test_voice_input_toggled_from_button() {
    let source = VoiceInputToggledFrom::Button;
    match source {
        VoiceInputToggledFrom::Button => {}
        _ => panic!("Expected Button variant"),
    }
}

#[test]
fn test_voice_input_toggled_from_key() {
    let source = VoiceInputToggledFrom::Key {
        state: KeyState::Pressed,
    };
    match source {
        VoiceInputToggledFrom::Key { state } => {
            assert_eq!(format!("{state:?}"), "Pressed");
        }
        _ => panic!("Expected Key variant"),
    }
}

#[test]
fn test_key_state_pressed_and_released() {
    assert_eq!(format!("{:?}", KeyState::Pressed), "Pressed");
    assert_eq!(format!("{:?}", KeyState::Released), "Released");
}

#[test]
fn test_voice_session_result_audio() {
    let result = VoiceSessionResult::Audio {
        wav_base64: "base64data".to_string(),
        session_duration_ms: 1000,
    };
    match result {
        VoiceSessionResult::Audio {
            wav_base64,
            session_duration_ms,
        } => {
            assert_eq!(wav_base64, "base64data");
            assert_eq!(session_duration_ms, 1000);
        }
        _ => panic!("Expected Audio variant"),
    }
}

#[test]
fn test_voice_session_result_aborted_none() {
    let result = VoiceSessionResult::Aborted {
        session_duration_ms: None,
    };
    match result {
        VoiceSessionResult::Aborted {
            session_duration_ms,
        } => {
            assert_eq!(session_duration_ms, None);
        }
        _ => panic!("Expected Aborted variant"),
    }
}

#[test]
fn test_voice_session_result_aborted_some() {
    let result = VoiceSessionResult::Aborted {
        session_duration_ms: Some(500),
    };
    match result {
        VoiceSessionResult::Aborted {
            session_duration_ms,
        } => {
            assert_eq!(session_duration_ms, Some(500));
        }
        _ => panic!("Expected Aborted variant"),
    }
}

#[test]
fn test_start_listening_error_display() {
    let err = StartListeningError::AlreadyRunning;
    let msg = format!("{err}");
    assert_eq!(msg, "Voice input is already running");

    let err = StartListeningError::AccessDenied;
    let msg = format!("{err}");
    assert_eq!(msg, "Microphone access denied");
}

#[test]
fn test_start_listening_error_debug() {
    let err = StartListeningError::AlreadyRunning;
    let debug = format!("{err:?}");
    assert!(debug.contains("AlreadyRunning"));
}
