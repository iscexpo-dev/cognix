use std::path::PathBuf;
use std::time::Instant;

use notify_debouncer_full::DebouncedEvent;
use notify_debouncer_full::notify::event::{
    CreateKind, DataChange, ModifyKind, RemoveKind, RenameMode,
};
use notify_debouncer_full::notify::{Event, EventKind};

use super::{BulkFilesystemWatcherEvent, deduplicate_and_merge_raw_notifier_events};

fn make_event(kind: EventKind, paths: &[&str]) -> DebouncedEvent {
    let event = Event {
        kind,
        paths: paths.iter().map(PathBuf::from).collect(),
        attrs: Default::default(),
    };
    DebouncedEvent::new(event, Instant::now())
}

#[test]
fn test_create_event_is_added() {
    let events = vec![make_event(
        EventKind::Create(CreateKind::Any),
        &["/tmp/new_file.txt"],
    )];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert!(result.added.contains(&PathBuf::from("/tmp/new_file.txt")));
    assert!(result.modified.is_empty());
    assert!(result.deleted.is_empty());
}

#[test]
fn test_modify_data_event_is_modified() {
    let events = vec![make_event(
        EventKind::Modify(ModifyKind::Data(DataChange::Content)),
        &["/tmp/changed.txt"],
    )];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert!(result.modified.contains(&PathBuf::from("/tmp/changed.txt")));
    assert!(result.added.is_empty());
}

#[test]
fn test_modify_any_event_is_modified() {
    let events = vec![make_event(
        EventKind::Modify(ModifyKind::Any),
        &["/tmp/changed_any.txt"],
    )];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert!(
        result
            .modified
            .contains(&PathBuf::from("/tmp/changed_any.txt"))
    );
}

#[test]
fn test_remove_event_is_deleted() {
    let events = vec![make_event(
        EventKind::Remove(RemoveKind::Any),
        &["/tmp/deleted.txt"],
    )];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert!(result.deleted.contains(&PathBuf::from("/tmp/deleted.txt")));
    assert!(result.added.is_empty());
    assert!(result.modified.is_empty());
}

#[test]
fn test_create_then_remove_is_noop() {
    // A file created and then removed within the debounce window should not
    // appear as either added or deleted. The deduplication produces an empty
    // update, which returns an error ("No update event produced").
    let events = vec![
        make_event(EventKind::Create(CreateKind::Any), &["/tmp/temp_file.txt"]),
        make_event(EventKind::Remove(RemoveKind::Any), &["/tmp/temp_file.txt"]),
    ];
    let result = deduplicate_and_merge_raw_notifier_events(&events);
    assert!(result.is_err());
}

#[test]
fn test_create_then_modify_is_added() {
    // A path created and then modified within the debounce window counts as "added".
    let events = vec![
        make_event(
            EventKind::Create(CreateKind::Any),
            &["/tmp/new_and_changed.txt"],
        ),
        make_event(
            EventKind::Modify(ModifyKind::Data(DataChange::Content)),
            &["/tmp/new_and_changed.txt"],
        ),
    ];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert!(
        result
            .added
            .contains(&PathBuf::from("/tmp/new_and_changed.txt"))
    );
    assert!(
        !result
            .modified
            .contains(&PathBuf::from("/tmp/new_and_changed.txt"))
    );
}

#[test]
fn test_rename_from_to_is_moved() {
    let events = vec![
        make_event(
            EventKind::Modify(ModifyKind::Name(RenameMode::From)),
            &["/tmp/old_name.txt"],
        ),
        make_event(
            EventKind::Modify(ModifyKind::Name(RenameMode::To)),
            &["/tmp/new_name.txt"],
        ),
    ];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert_eq!(
        result.moved.get(&PathBuf::from("/tmp/new_name.txt")),
        Some(&PathBuf::from("/tmp/old_name.txt"))
    );
}

#[test]
fn test_rename_both_is_moved() {
    let events = vec![make_event(
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
        &["/tmp/from.txt", "/tmp/to.txt"],
    )];
    let result = deduplicate_and_merge_raw_notifier_events(&events).unwrap();
    assert_eq!(
        result.moved.get(&PathBuf::from("/tmp/to.txt")),
        Some(&PathBuf::from("/tmp/from.txt"))
    );
}

#[test]
fn test_empty_events_return_error() {
    let result = deduplicate_and_merge_raw_notifier_events(&[]);
    assert!(result.is_err());
}

#[test]
fn test_added_or_updated_iter() {
    let mut event = BulkFilesystemWatcherEvent::default();
    event.added.insert(PathBuf::from("/tmp/a.txt"));
    event.modified.insert(PathBuf::from("/tmp/b.txt"));

    let iter: Vec<&PathBuf> = event.added_or_updated_iter().collect();
    assert_eq!(iter.len(), 2);
    assert!(iter.contains(&&PathBuf::from("/tmp/a.txt")));
    assert!(iter.contains(&&PathBuf::from("/tmp/b.txt")));
}

#[test]
fn test_added_or_updated_set() {
    let mut event = BulkFilesystemWatcherEvent::default();
    event.added.insert(PathBuf::from("/tmp/a.txt"));
    event.modified.insert(PathBuf::from("/tmp/b.txt"));

    let set = event.added_or_updated_set();
    assert_eq!(set.len(), 2);
    assert!(set.contains(&PathBuf::from("/tmp/a.txt")));
    assert!(set.contains(&PathBuf::from("/tmp/b.txt")));
}

#[test]
fn test_is_empty() {
    let empty = BulkFilesystemWatcherEvent::default();
    assert!(empty.is_empty());

    let mut non_empty = BulkFilesystemWatcherEvent::default();
    non_empty.added.insert(PathBuf::from("/tmp/a.txt"));
    assert!(!non_empty.is_empty());
}
