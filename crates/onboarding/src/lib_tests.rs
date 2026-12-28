use super::{AI_FEATURES, COGNIX_DRIVE_FEATURES, OnboardingIntention, SessionDefault};

#[test]
fn test_onboarding_intention_agent_driven_development() {
    let intention = OnboardingIntention::AgentDrivenDevelopment;
    assert_eq!(format!("{intention}"), "agent_driven");
}

#[test]
fn test_onboarding_intention_terminal() {
    let intention = OnboardingIntention::Terminal;
    assert_eq!(format!("{intention}"), "terminal");
}

#[test]
fn test_onboarding_intention_partial_eq() {
    assert_eq!(OnboardingIntention::Terminal, OnboardingIntention::Terminal);
    assert_eq!(
        OnboardingIntention::AgentDrivenDevelopment,
        OnboardingIntention::AgentDrivenDevelopment
    );
    assert_ne!(
        OnboardingIntention::Terminal,
        OnboardingIntention::AgentDrivenDevelopment
    );
}

#[test]
fn test_onboarding_intention_clone_copy() {
    let intention = OnboardingIntention::Terminal;
    let copied = intention; // Copy, not move
    assert_eq!(copied, OnboardingIntention::Terminal);
    assert_eq!(intention, OnboardingIntention::Terminal);
}

#[test]
fn test_session_default_agent() {
    let mode = SessionDefault::Agent;
    assert_eq!(format!("{mode}"), "agent");
}

#[test]
fn test_session_default_terminal() {
    let mode = SessionDefault::Terminal;
    assert_eq!(format!("{mode}"), "terminal");
}

#[test]
fn test_session_default_default() {
    let mode = SessionDefault::default();
    assert_eq!(mode, SessionDefault::Agent);
}

#[test]
fn test_session_default_partial_eq() {
    assert_eq!(SessionDefault::Agent, SessionDefault::Agent);
    assert_eq!(SessionDefault::Terminal, SessionDefault::Terminal);
    assert_ne!(SessionDefault::Agent, SessionDefault::Terminal);
}

#[test]
fn test_ai_features_non_empty() {
    assert!(!AI_FEATURES.is_empty());
    assert!(AI_FEATURES.contains(&"Cognix agents"));
    assert!(AI_FEATURES.contains(&"Prompt suggestions"));
}

#[test]
fn test_cognix_drive_features() {
    assert_eq!(COGNIX_DRIVE_FEATURES, &["Cognix Drive", "Session Sharing"]);
}
