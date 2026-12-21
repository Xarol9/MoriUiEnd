//! UI page structure and page-level configuration.

use serde::{Deserialize, Serialize};

use crate::ids::PageId;
use crate::property::PropertyMap;
use crate::settings::{LayoutSettings, ResponsiveSettings};

/// A single page in a UI document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// Stable page identifier.
    pub id: PageId,

    /// Human-readable page name.
    pub name: String,

    /// Root component of the page.
    pub root: Option<crate::component::ComponentNode>,

    /// Page-specific settings.
    pub settings: PageSettings,
}

impl Page {
    /// Creates a new empty page.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: PageId::new(),
            name: name.into(),
            root: None,
            settings: PageSettings::default(),
        }
    }
}

/// Page-level settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PageSettings {
    /// Optional page-specific layout configuration.
    pub layout: Option<LayoutSettings>,

    /// Optional page-specific responsive configuration.
    pub responsive: Option<ResponsiveSettings>,

    /// Optional page-specific theme.
    pub theme: Option<String>,

    /// Page-level default values overriding global values by key.
    pub default_values: PropertyMap,
}
