use super::model::{
    GenericStringObject, NewApp, NewGenericStringObject, NewNotebook, NewWorkflow, Notebook,
    Workflow,
};

#[test]
fn test_new_app_construction() {
    let new_app = NewApp {
        active_window_id: Some(42),
    };
    assert_eq!(new_app.active_window_id, Some(42));
}

#[test]
fn test_new_app_no_active_window() {
    let new_app = NewApp {
        active_window_id: None,
    };
    assert_eq!(new_app.active_window_id, None);
}

#[test]
fn test_workflow_construction() {
    let workflow = Workflow {
        id: 1,
        data: "workflow data".to_string(),
    };
    assert_eq!(workflow.id, 1);
    assert_eq!(workflow.data, "workflow data");
}

#[test]
fn test_new_workflow_construction() {
    let new_workflow = NewWorkflow {
        data: "new workflow".to_string(),
    };
    assert_eq!(new_workflow.data, "new workflow");
}

#[test]
fn test_generic_string_object_construction() {
    let obj = GenericStringObject {
        id: 5,
        data: "hello".to_string(),
    };
    assert_eq!(obj.id, 5);
    assert_eq!(obj.data, "hello");
}

#[test]
fn test_new_generic_string_object_construction() {
    let new_obj = NewGenericStringObject {
        data: "test data",
    };
    assert_eq!(new_obj.data, "test data");
}

#[test]
fn test_notebook_construction() {
    let notebook = Notebook {
        id: 3,
        title: Some("My Notebook".to_string()),
        data: Some("notebook data".to_string()),
        ai_document_id: Some("doc-123".to_string()),
    };
    assert_eq!(notebook.id, 3);
    assert_eq!(notebook.title, Some("My Notebook".to_string()));
    assert_eq!(notebook.data, Some("notebook data".to_string()));
    assert_eq!(notebook.ai_document_id, Some("doc-123".to_string()));
}

#[test]
fn test_new_notebook_construction() {
    let new_notebook = NewNotebook {
        title: Some("New Notebook".to_string()),
        data: None,
        ai_document_id: None,
    };
    assert_eq!(new_notebook.title, Some("New Notebook".to_string()));
    assert_eq!(new_notebook.data, None);
    assert_eq!(new_notebook.ai_document_id, None);
}
