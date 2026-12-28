use super::auth::UserUid;
use super::cloud_object::ObjectIdType;
use super::ids::{
    ClientId, FolderId, HashableId, ParseServerIdError, ServerId, ServerIdAndType, SyncId,
    ToServerId, parse_sqlite_id_to_uid,
};
use crate::server_id_traits;

const VALID_SERVER_ID: &str = "0123456789012345678901";

#[test]
fn test_server_id_try_from_valid_string() {
    let id = ServerId::try_from(VALID_SERVER_ID).unwrap();
    assert_eq!(String::from(id), VALID_SERVER_ID);
    assert_eq!(id.to_string(), VALID_SERVER_ID);
    assert_eq!(format!("{id:?}"), format!("ServerId({VALID_SERVER_ID})"));
}

#[test]
fn test_server_id_try_from_invalid_length() {
    let err = ServerId::try_from("too-short").unwrap_err();
    match err {
        ParseServerIdError::InvalidLength { len } => assert_eq!(len, 9),
    }
    assert_eq!(
        format!("{err}"),
        "ServerId must be exactly 22 characters, got 9"
    );
}

#[test]
fn test_server_id_try_from_string() {
    let id = ServerId::try_from(VALID_SERVER_ID.to_string()).unwrap();
    assert_eq!(id.uid(), VALID_SERVER_ID);
}

#[test]
fn test_server_id_from_i64_deterministic() {
    let id = ServerId::from(123i64);
    assert_eq!(String::from(id), "test_uid00000000000123");
    assert_eq!(id.uid(), "test_uid00000000000123");
}

#[test]
fn test_server_id_sqlite_type_and_uid_hash() {
    let id = ServerId::try_from(VALID_SERVER_ID).unwrap();
    assert_eq!(
        id.sqlite_type_and_uid_hash(ObjectIdType::Notebook),
        format!("Notebook-{VALID_SERVER_ID}")
    );
    assert_eq!(
        id.sqlite_type_and_uid_hash(ObjectIdType::Workflow),
        format!("Workflow-{VALID_SERVER_ID}")
    );
}

#[test]
fn test_server_id_and_type_sqlite_hash() {
    let id = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let with_type = ServerIdAndType {
        id,
        id_type: ObjectIdType::Folder,
    };
    assert_eq!(
        with_type.sqlite_type_and_uid_hash(),
        format!("Folder-{VALID_SERVER_ID}")
    );
}

#[test]
fn test_server_id_serde_roundtrip() {
    let id = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let json = serde_json::to_string(&id).unwrap();
    assert_eq!(json, format!("\"{VALID_SERVER_ID}\""));
    let decoded: ServerId = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, id);
}

#[test]
fn test_server_id_deserialize_invalid_length() {
    let result: Result<ServerId, _> = serde_json::from_str("\"short\"");
    assert!(result.is_err());
}

#[test]
fn test_client_id_roundtrip_hash() {
    let id = ClientId::new();
    let hash = id.to_hash();
    assert!(hash.starts_with("Client-"));
    assert_eq!(id.sqlite_hash(), hash);
    assert_eq!(ClientId::from_hash(&hash), Some(id));
    assert_eq!(ClientId::from_hash("not-a-client-id"), None);
}

#[test]
fn test_client_id_from_string() {
    let id = ClientId::new();
    let parsed = ClientId::from(id.to_string());
    assert_eq!(parsed, id);
}

#[test]
fn test_client_id_default_is_unique() {
    let a = ClientId::default();
    let b = ClientId::default();
    assert_ne!(a, b);
}

#[test]
fn test_sync_id_client_uid_and_accessors() {
    let client = ClientId::new();
    let sync = SyncId::ClientId(client);
    assert_eq!(sync.uid(), client.to_string());
    assert_eq!(sync.into_client(), Some(client));
    assert_eq!(sync.into_server(), None);
    assert_eq!(sync.to_string(), client.to_string());
    assert_eq!(
        sync.sqlite_uid_hash(ObjectIdType::Notebook),
        client.sqlite_hash()
    );
}

#[test]
fn test_sync_id_server_uid_and_accessors() {
    let server = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let sync = SyncId::ServerId(server);
    assert_eq!(sync.uid(), VALID_SERVER_ID);
    assert_eq!(sync.into_server(), Some(server));
    assert_eq!(sync.into_client(), None);
    assert_eq!(sync.to_string(), VALID_SERVER_ID);
    assert_eq!(
        sync.sqlite_uid_hash(ObjectIdType::Workflow),
        format!("Workflow-{VALID_SERVER_ID}")
    );
}

#[test]
fn test_sync_id_from_server_id() {
    let server = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let sync: SyncId = server.into();
    assert_eq!(sync, SyncId::ServerId(server));
}

#[test]
fn test_sync_id_from_object_id() {
    let folder = FolderId::from(ServerId::try_from(VALID_SERVER_ID).unwrap());
    let sync = SyncId::from_object_id(folder);
    match sync {
        SyncId::ServerId(id) => assert_eq!(id.uid(), VALID_SERVER_ID),
        _ => panic!("expected server id"),
    }
}

#[test]
fn test_sync_id_serde_roundtrip_client_and_server() {
    let client = ClientId::new();
    let client_sync = SyncId::ClientId(client);
    let json = serde_json::to_string(&client_sync).unwrap();
    assert_eq!(json, format!("\"{}\"", client.to_hash()));
    let decoded: SyncId = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, client_sync);

    let server = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let server_sync = SyncId::ServerId(server);
    let json = serde_json::to_string(&server_sync).unwrap();
    assert_eq!(json, format!("\"{VALID_SERVER_ID}\""));
    let decoded: SyncId = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, server_sync);
}

#[test]
fn test_folder_id_hashable_traits() {
    let server = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let folder = FolderId::from(server);
    let hash = folder.to_hash();
    assert_eq!(hash, format!("Folder-{VALID_SERVER_ID}"));
    assert_eq!(FolderId::from_hash(&hash), Some(folder));
    assert_eq!(FolderId::from_hash("Workflow-id"), None);
    assert_eq!(folder.to_server_id(), server);
    let from_uid: FolderId = "0123456789012345678901".to_string().into();
    assert_eq!(from_uid, folder);
    assert_eq!(String::from(folder), VALID_SERVER_ID);
}

#[test]
fn test_parse_sqlite_id_to_uid() {
    assert_eq!(
        parse_sqlite_id_to_uid("Workflow-abc123".to_string()),
        Ok("abc123".to_string())
    );
    assert_eq!(
        parse_sqlite_id_to_uid("no-prefix-here".to_string()),
        Ok("here".to_string())
    );
}

#[test]
fn test_object_id_type_sqlite_prefixes() {
    assert_eq!(ObjectIdType::Notebook.sqlite_prefix(), "Notebook");
    assert_eq!(ObjectIdType::Workflow.sqlite_prefix(), "Workflow");
    assert_eq!(ObjectIdType::Folder.sqlite_prefix(), "Folder");
    assert_eq!(
        ObjectIdType::GenericStringObject.sqlite_prefix(),
        "GenericStringObject"
    );
}

#[test]
fn test_user_uid_basics() {
    let uid = UserUid::new("firebase-user-123");
    assert_eq!(uid.as_str(), "firebase-user-123");
    assert_eq!(uid.as_string(), "firebase-user-123");
    assert_eq!(uid.to_string(), "firebase-user-123");
    assert_eq!(format!("{uid:?}"), "UserUid(firebase-user-123)");
    assert_eq!(uid, UserUid::new("firebase-user-123"));
}

#[test]
fn test_user_uid_default_is_empty() {
    let uid = UserUid::default();
    assert_eq!(uid.as_str(), "");
    assert_eq!(uid.to_string(), "");
}

#[test]
fn test_user_uid_into_cynic_id() {
    let uid = UserUid::new("abc");
    let id: cynic::Id = uid.into();
    assert_eq!(id.inner(), "abc");
}

#[test]
fn test_user_uid_serde_roundtrip() {
    let uid = UserUid::new("serde-user");
    let json = serde_json::to_string(&uid).unwrap();
    assert_eq!(json, "\"serde-user\"");
    let decoded: UserUid = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, uid);
}

// Verify that the exported macro is usable downstream.
server_id_traits!(TestMacroId, "TestMacro");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
struct TestMacroId(ServerId);

#[test]
fn test_server_id_traits_macro() {
    let server = ServerId::try_from(VALID_SERVER_ID).unwrap();
    let id = TestMacroId(server);
    assert_eq!(id.to_hash(), format!("TestMacro-{VALID_SERVER_ID}"));
    assert_eq!(TestMacroId::from_hash(&id.to_hash()), Some(id));
    assert_eq!(id.to_server_id(), server);
}
