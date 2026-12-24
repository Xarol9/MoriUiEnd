//! Transient lifecycle state for an editor document session.
//!
//! Lifecycle state is deliberately not part of the serialized UI Document.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    Clean,
    Modified,
    Loading,
    Saving,
    Autosaving,
    Recovering,
    Migrating,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OperationKind {
    Loading,
    Saving,
    Autosaving,
    Recovering,
    Migrating,
}

#[derive(Debug, Clone, Copy)]
struct Operation {
    kind: OperationKind,
    previous_state: LifecycleState,
    revision_at_start: u64,
}

/// Tracks transient document state and revision numbers.
///
/// `saved_revision` represents the last revision written to the primary file.
/// Autosave has its own revision marker and never makes the document clean.
#[derive(Debug, Clone)]
pub struct DocumentLifecycle {
    state: LifecycleState,
    revision: u64,
    saved_revision: u64,
    autosaved_revision: Option<u64>,
    operation: Option<Operation>,
    failed_from: Option<LifecycleState>,
}

impl Default for DocumentLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentLifecycle {
    pub fn new() -> Self {
        Self {
            state: LifecycleState::Clean,
            revision: 0,
            saved_revision: 0,
            autosaved_revision: None,
            operation: None,
            failed_from: None,
        }
    }

    pub fn state(&self) -> LifecycleState {
        self.state
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn saved_revision(&self) -> u64 {
        self.saved_revision
    }

    pub fn autosaved_revision(&self) -> Option<u64> {
        self.autosaved_revision
    }

    pub fn is_modified(&self) -> bool {
        self.revision != self.saved_revision
    }

    /// Records a document edit.
    ///
    /// Edits are allowed during Saving and Autosaving. The operation's
    /// revision snapshot ensures that later edits are not marked as saved.
    pub fn mark_modified(&mut self) -> Result<u64, &'static str> {
        if !matches!(
            self.state,
            LifecycleState::Clean
                | LifecycleState::Modified
                | LifecycleState::Saving
                | LifecycleState::Autosaving
        ) {
            return Err("Document cannot be modified in the current state");
        }

        self.revision = self
            .revision
            .checked_add(1)
            .ok_or("Document revision counter overflow")?;

        if matches!(self.state, LifecycleState::Clean | LifecycleState::Modified) {
            self.state = LifecycleState::Modified;
        }

        Ok(self.revision)
    }

    pub fn begin_loading(&mut self) -> Result<(), &'static str> {
        self.begin_operation(
            OperationKind::Loading,
            LifecycleState::Loading,
            &[LifecycleState::Clean, LifecycleState::Modified],
        )
    }

    /// Replaces the current session with a successfully loaded document.
    pub fn complete_loading(&mut self) -> Result<(), &'static str> {
        self.take_operation(OperationKind::Loading)?;

        self.revision = 0;
        self.saved_revision = 0;
        self.autosaved_revision = None;
        self.state = LifecycleState::Clean;
        Ok(())
    }

    pub fn begin_saving(&mut self) -> Result<(), &'static str> {
        self.begin_operation(
            OperationKind::Saving,
            LifecycleState::Saving,
            &[LifecycleState::Clean, LifecycleState::Modified],
        )
    }

    /// Marks only the revision captured when saving began as persisted.
    pub fn complete_saving(&mut self) -> Result<(), &'static str> {
        let operation = self.take_operation(OperationKind::Saving)?;

        self.saved_revision = operation.revision_at_start;
        self.update_stable_state();
        Ok(())
    }

    pub fn begin_autosaving(&mut self) -> Result<(), &'static str> {
        self.begin_operation(
            OperationKind::Autosaving,
            LifecycleState::Autosaving,
            &[LifecycleState::Modified],
        )
    }

    /// Records the autosaved revision without changing the primary save state.
    pub fn complete_autosaving(&mut self) -> Result<(), &'static str> {
        let operation = self.take_operation(OperationKind::Autosaving)?;

        self.autosaved_revision = Some(operation.revision_at_start);
        self.update_stable_state();
        Ok(())
    }

    pub fn begin_recovering(&mut self) -> Result<(), &'static str> {
        self.begin_operation(
            OperationKind::Recovering,
            LifecycleState::Recovering,
            &[LifecycleState::Clean, LifecycleState::Modified],
        )
    }

    /// A recovered document is treated as modified until explicitly saved.
    pub fn complete_recovering(&mut self) -> Result<(), &'static str> {
        self.take_operation(OperationKind::Recovering)?;

        self.revision = 1;
        self.saved_revision = 0;
        self.autosaved_revision = None;
        self.state = LifecycleState::Modified;
        Ok(())
    }

    pub fn begin_migrating(&mut self) -> Result<(), &'static str> {
        self.begin_operation(
            OperationKind::Migrating,
            LifecycleState::Migrating,
            &[LifecycleState::Clean, LifecycleState::Modified],
        )
    }

    /// Completes migration.
    ///
    /// `changed` indicates whether migration modified document data.
    /// `persisted` indicates whether the migrated result was safely saved.
    pub fn complete_migrating(
        &mut self,
        changed: bool,
        persisted: bool,
    ) -> Result<(), &'static str> {
        let operation = self.operation.ok_or("No active operation")?;

        if operation.kind != OperationKind::Migrating {
            return Err("A different operation is active");
        }

        // Validate the revision before consuming the active operation.
        let next_revision = if changed {
            Some(
                self.revision
                    .checked_add(1)
                    .ok_or("Document revision counter overflow")?,
            )
        } else {
            None
        };

        self.operation = None;

        if let Some(revision) = next_revision {
            self.revision = revision;
        }

        if persisted {
            self.saved_revision = self.revision;
        }

        self.update_stable_state();
        Ok(())
    }

    /// Moves the current operation into Error while retaining its origin.
    pub fn fail_operation(&mut self) -> Result<(), &'static str> {
        let operation = self.operation.take().ok_or("No active operation")?;

        self.failed_from = Some(operation.previous_state);
        self.state = LifecycleState::Error;
        Ok(())
    }

    /// Restores the stable state that existed before the failed operation.
    pub fn recover_from_error(&mut self) -> Result<(), &'static str> {
        if self.state != LifecycleState::Error {
            return Err("Lifecycle is not in Error state");
        }

        self.state = self
            .failed_from
            .take()
            .ok_or("Missing previous lifecycle state")?;

        self.update_stable_state();
        Ok(())
    }

    fn begin_operation(
        &mut self,
        kind: OperationKind,
        state: LifecycleState,
        allowed_states: &[LifecycleState],
    ) -> Result<(), &'static str> {
        if !allowed_states.contains(&self.state) || self.operation.is_some() {
            return Err("Operation is not allowed in the current state");
        }

        self.operation = Some(Operation {
            kind,
            previous_state: self.state,
            revision_at_start: self.revision,
        });

        self.failed_from = None;
        self.state = state;
        Ok(())
    }

    fn take_operation(&mut self, expected: OperationKind) -> Result<Operation, &'static str> {
        let operation = self.operation.ok_or("No active operation")?;

        if operation.kind != expected {
            return Err("A different operation is active");
        }

        self.operation = None;
        Ok(operation)
    }

    fn update_stable_state(&mut self) {
        self.state = if self.is_modified() {
            LifecycleState::Modified
        } else {
            LifecycleState::Clean
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_revision_overflow_preserves_active_operation() {
        let mut lifecycle = DocumentLifecycle::new();

        lifecycle.revision = u64::MAX;
        lifecycle.state = LifecycleState::Modified;

        lifecycle.begin_migrating().unwrap();

        assert!(lifecycle.complete_migrating(true, false).is_err());

        assert_eq!(lifecycle.state(), LifecycleState::Migrating);
        assert!(lifecycle.operation.is_some());

        lifecycle.complete_migrating(false, false).unwrap();

        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert_eq!(lifecycle.revision(), u64::MAX);
    }
}
