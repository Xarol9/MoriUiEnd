//! UI Document Model for Morivis UI Engine.
//!
//! Defines the structural foundation of application UI documents.

pub mod lifecycle;
pub mod loading;

pub mod component;
pub mod component_definition;
pub mod document;
pub mod ids;
pub mod metadata;
pub mod page;
pub mod property;
pub mod resolver;
pub mod resource;
pub mod settings;
pub mod style;
pub mod validation;

pub use component::{ComponentKind, ComponentNode};
pub use component_definition::ComponentDefinition;
pub use document::Document;
pub use ids::{ComponentDefinitionId, ComponentId, DocumentId, PageId, ResourceId, StyleId};
pub use page::{Page, PageSettings};
pub use property::{PropertyMap, PropertyValue};
pub use resource::{Resource, ResourceType};
pub use settings::{GlobalSettings, LayoutSettings, ResolvedPageSettings, ResponsiveSettings};
pub use style::Style;

pub use metadata::DocumentMetadata;

pub use resolver::{ResolvePropertiesError, resolve_component_properties};

pub use validation::{
    ComponentScope, DEFAULT_MAX_COMPONENT_DEPTH, DEFAULT_MAX_PROPERTY_DEPTH, ValidationCode,
    ValidationIssue, ValidationLocation, ValidationReport, validate_document,
};

pub use lifecycle::{DocumentLifecycle, LifecycleState};

pub use loading::{
    ABSOLUTE_MAX_FILE_SIZE, ABSOLUTE_MAX_JSON_DEPTH, DEFAULT_MAX_FILE_SIZE, DEFAULT_MAX_JSON_DEPTH,
    DocumentLoadError, DocumentLoadOptions, DocumentLoadResult, load_document_from_bytes,
    load_document_from_path, load_document_from_reader,
};
