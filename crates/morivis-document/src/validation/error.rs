//! Structured validation errors and diagnostics.

use crate::ids::{ComponentDefinitionId, ComponentId, PageId, ResourceId, StyleId};

/// Scope containing a component tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentScope {
    Page(PageId),
    SharedDefinition(ComponentDefinitionId),
}

/// Location of a validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationLocation {
    Document,
    Page {
        page_id: PageId,
    },
    Component {
        scope: ComponentScope,
        component_path: Vec<ComponentId>,
    },
    SharedDefinition {
        definition_id: ComponentDefinitionId,
    },
    Resource {
        resource_id: ResourceId,
    },
    Style {
        style_id: StyleId,
    },
}

/// Machine-readable validation issue category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationCode {
    InvalidFormatVersion,
    DuplicatePageId,
    DuplicateComponentId,
    RegistryIdMismatch,
    MissingSharedDefinition,
    SharedDefinitionCycle,
    ComponentTreeDepthExceeded,
    SharedDefinitionDepthExceeded,
    InvalidLayoutDimension,
    InvalidThemeIdentifier,
    EmptyPropertyName,
    NonFiniteFloat,
    EmptyCustomTypeId,
    PropertyDepthExceeded,
}

/// One validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub code: ValidationCode,
    pub location: ValidationLocation,
    pub message: String,
}

/// Complete document validation result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationReport {
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    /// Returns true when no validation issues were found.
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }

    /// Returns the number of detected issues.
    pub fn issue_count(&self) -> usize {
        self.issues.len()
    }

    /// Adds a validation issue.
    pub fn add_issue(
        &mut self,
        code: ValidationCode,
        location: ValidationLocation,
        message: impl Into<String>,
    ) {
        self.issues.push(ValidationIssue {
            code,
            location,
            message: message.into(),
        });
    }
}
