//! Extensible component property values.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A collection of named component properties.
pub type PropertyMap = BTreeMap<String, PropertyValue>;

/// A serializable property value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum PropertyValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<PropertyValue>),
    Object(PropertyMap),

    /// A custom value defined by an external component implementation.
    Custom {
        type_id: String,
        data: serde_json::Value,
    },
}

impl PropertyValue {
    /// Creates a custom property value.
    pub fn custom(type_id: impl Into<String>, data: serde_json::Value) -> Self {
        Self::Custom {
            type_id: type_id.into(),
            data,
        }
    }
}
