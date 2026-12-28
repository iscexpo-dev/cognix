use super::{
    AIAgentActionId, AIConversationId, EntrypointType, PassiveSuggestionTriggerType, TaskId,
};

#[test]
fn test_ai_conversation_id_new_and_display() {
    let id = AIConversationId::new();
    let display = format!("{id}");
    assert!(!display.is_empty());
}

#[test]
fn test_ai_conversation_id_clone() {
    let id = AIConversationId::new();
    let cloned = id.clone();
    assert_eq!(id, cloned);
}

#[test]
fn test_ai_conversation_id_try_from_string() {
    let id = AIConversationId::try_from("a1b2c3d4-e5f6-7890-abcd-ef1234567890".to_string());
    assert!(id.is_ok());
    assert_eq!(
        id.unwrap().to_string(),
        "a1b2c3d4-e5f6-7890-abcd-ef1234567890"
    );
}

#[test]
fn test_ai_agent_action_id_from_string() {
    let id: AIAgentActionId = "action-123".to_string().into();
    let display = format!("{id}");
    assert_eq!(display, "action-123");
}

#[test]
fn test_task_id_new_and_display() {
    let id = TaskId::new("task-456".to_string());
    let display = format!("{id}");
    assert_eq!(display, "task-456");
}

#[test]
fn test_task_id_deref_to_str() {
    let id = TaskId::new("task-456".to_string());
    assert_eq!(&*id, "task-456");
}

#[test]
fn test_entrypoint_type_user_initiated() {
    let entrypoint = EntrypointType::UserInitiated;
    assert_eq!(entrypoint.entrypoint(), "USER_INITIATED");
}

#[test]
fn test_entrypoint_type_agent_initiated() {
    let entrypoint = EntrypointType::AgentInitiated;
    assert_eq!(entrypoint.entrypoint(), "AGENT_INITIATED");
}

#[test]
fn test_entrypoint_type_onboarding_fix_an_issue() {
    let entrypoint = EntrypointType::Onboarding {
        chip_type: super::OnboardingChipType::FixAnIssue,
    };
    assert_eq!(entrypoint.entrypoint(), "ONBOARDING.FIX_AN_ISSUE");
}

#[test]
fn test_passive_suggestion_trigger_type_files_changed() {
    let trigger = PassiveSuggestionTriggerType::FilesChanged;
    let entrypoint = EntrypointType::TriggerPassiveSuggestion {
        trigger: Some(trigger),
    };
    assert_eq!(
        entrypoint.entrypoint(),
        "TRIGGER_SUGGEST_PROMPT.FILES_CHANGED"
    );
}

#[test]
fn test_passive_suggestion_trigger_type_command_run() {
    let trigger = PassiveSuggestionTriggerType::CommandRun;
    let entrypoint = EntrypointType::TriggerPassiveSuggestion {
        trigger: Some(trigger),
    };
    assert_eq!(
        entrypoint.entrypoint(),
        "TRIGGER_SUGGEST_PROMPT.COMMAND_RUN"
    );
}
