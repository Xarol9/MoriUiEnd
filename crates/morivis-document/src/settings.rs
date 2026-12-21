//! Global and shared document settings.

use serde::{Deserialize, Serialize};

use crate::property::PropertyMap;

/// Global settings inherited by document pages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GlobalSettings {
    /// Default layout configuration.
    pub layout: LayoutSettings,

    /// Default responsive configuration.
    pub responsive: ResponsiveSettings,

    /// Identifier of the document's default theme.
    pub theme: Option<String>,

    /// Default property values available to pages and components.
    pub default_values: PropertyMap,
}

/// Layout configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LayoutSettings {
    /// Default content width.
    pub width: Option<f32>,

    /// Default content height.
    pub height: Option<f32>,
}

/// Responsive configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ResponsiveSettings {
    /// Whether responsive behavior is enabled.
    pub enabled: Option<bool>,
}

/// Effective settings after applying page-level overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ResolvedPageSettings {
    /// Effective layout configuration.
    pub layout: LayoutSettings,

    /// Effective responsive configuration.
    pub responsive: ResponsiveSettings,

    /// Effective theme identifier.
    pub theme: Option<String>,

    /// Merged default values.
    pub default_values: PropertyMap,
}

impl GlobalSettings {
    /// Resolves global settings together with page-specific overrides.
    ///
    /// Page values take priority over global values.
    /// Default values are merged by key, with page values taking priority.
    pub fn resolve_page(&self, page: &crate::page::PageSettings) -> ResolvedPageSettings {
        let page_layout = page.layout.as_ref();
        let page_responsive = page.responsive.as_ref();

        let mut default_values = self.default_values.clone();
        default_values.extend(page.default_values.clone());

        ResolvedPageSettings {
            layout: LayoutSettings {
                width: page_layout
                    .and_then(|layout| layout.width)
                    .or(self.layout.width),
                height: page_layout
                    .and_then(|layout| layout.height)
                    .or(self.layout.height),
            },
            responsive: ResponsiveSettings {
                enabled: page_responsive
                    .and_then(|responsive| responsive.enabled)
                    .or(self.responsive.enabled),
            },
            theme: page.theme.clone().or_else(|| self.theme.clone()),
            default_values,
        }
    }
}
