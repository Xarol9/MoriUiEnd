//! Document integrity validation.

mod error;
mod validator;

pub use error::{
    ComponentScope, ValidationCode, ValidationIssue, ValidationLocation, ValidationReport,
};

pub use validator::{DEFAULT_MAX_COMPONENT_DEPTH, DEFAULT_MAX_PROPERTY_DEPTH, validate_document};
