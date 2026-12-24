use morivis_document::{DocumentLifecycle, LifecycleState};

#[test]
fn new_lifecycle_starts_clean() {
    let lifecycle = DocumentLifecycle::new();

    assert_eq!(lifecycle.state(), LifecycleState::Clean);
    assert_eq!(lifecycle.revision(), 0);
    assert_eq!(lifecycle.saved_revision(), 0);
    assert!(!lifecycle.is_modified());
}

#[test]
fn editing_marks_document_modified() {
    let mut lifecycle = DocumentLifecycle::new();

    assert_eq!(lifecycle.mark_modified(), Ok(1));
    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert!(lifecycle.is_modified());
}

#[test]
fn successful_save_marks_captured_revision_as_saved() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_saving().unwrap();
    lifecycle.complete_saving().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Clean);
    assert_eq!(lifecycle.saved_revision(), 1);
}

#[test]
fn edits_during_saving_remain_modified() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_saving().unwrap();
    lifecycle.mark_modified().unwrap();
    lifecycle.complete_saving().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert_eq!(lifecycle.revision(), 2);
    assert_eq!(lifecycle.saved_revision(), 1);
}

#[test]
fn autosave_does_not_mark_primary_document_clean() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_autosaving().unwrap();
    lifecycle.complete_autosaving().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert_eq!(lifecycle.autosaved_revision(), Some(1));
    assert_eq!(lifecycle.saved_revision(), 0);
}

#[test]
fn edits_during_autosaving_are_not_marked_as_autosaved() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_autosaving().unwrap();
    lifecycle.mark_modified().unwrap();
    lifecycle.complete_autosaving().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert_eq!(lifecycle.autosaved_revision(), Some(1));
    assert_eq!(lifecycle.revision(), 2);
}

#[test]
fn recovered_document_is_marked_modified() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.begin_recovering().unwrap();
    lifecycle.complete_recovering().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert!(lifecycle.is_modified());
}

#[test]
fn failed_loading_can_restore_previous_state() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_loading().unwrap();
    lifecycle.fail_operation().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Error);

    lifecycle.recover_from_error().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert!(lifecycle.is_modified());
}

#[test]
fn successful_migration_can_leave_document_modified() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.begin_migrating().unwrap();
    lifecycle.complete_migrating(true, false).unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert_eq!(lifecycle.revision(), 1);
}

#[test]
fn persisted_migration_leaves_document_clean() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.begin_migrating().unwrap();
    lifecycle.complete_migrating(true, true).unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Clean);
    assert_eq!(lifecycle.revision(), 1);
    assert_eq!(lifecycle.saved_revision(), 1);
}

#[test]
fn invalid_operation_transition_is_rejected() {
    let mut lifecycle = DocumentLifecycle::new();

    assert!(lifecycle.begin_autosaving().is_err());
    assert!(lifecycle.complete_saving().is_err());
    assert_eq!(lifecycle.state(), LifecycleState::Clean);
}

#[test]
fn failed_saving_restores_modified_state_after_edit() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_saving().unwrap();
    lifecycle.mark_modified().unwrap();

    lifecycle.fail_operation().unwrap();
    lifecycle.recover_from_error().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert_eq!(lifecycle.revision(), 2);
    assert_eq!(lifecycle.saved_revision(), 0);
    assert!(lifecycle.is_modified());
}

#[test]
fn failed_saving_without_edits_restores_previous_stable_state() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.begin_saving().unwrap();
    lifecycle.fail_operation().unwrap();
    lifecycle.recover_from_error().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Clean);
    assert!(!lifecycle.is_modified());
}

#[test]
fn failed_autosaving_restores_modified_state() {
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();
    lifecycle.begin_autosaving().unwrap();
    lifecycle.fail_operation().unwrap();
    lifecycle.recover_from_error().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert!(lifecycle.is_modified());
}
