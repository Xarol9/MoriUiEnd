//! Root UI document structure.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::component_definition::ComponentDefinition;
use crate::ids::{ComponentDefinitionId, DocumentId, PageId, ResourceId, StyleId};
use crate::metadata::DocumentMetadata;
use crate::page::Page;
use crate::resource::Resource;
use crate::settings::GlobalSettings;
use crate::style::Style;

/// Main UI document containing application interface definitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// Stable document identifier.
    pub id: DocumentId,

    /// Document metadata.
    pub metadata: DocumentMetadata,

    /// Document format version.
    pub format_version: u32,

    /// Global document settings.
    pub global_settings: GlobalSettings,

    /// Ordered pages belonging to this document.
    pub pages: Vec<Page>,

    /// Shared component definitions indexed by their identifiers.
    pub shared_components: BTreeMap<ComponentDefinitionId, ComponentDefinition>,

    /// Resources used by pages and components.
    pub resources: BTreeMap<ResourceId, Resource>,

    /// Shared styles indexed by their identifiers.
    pub styles: BTreeMap<StyleId, Style>,
}

impl Document {
    /// Creates a new empty UI document.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: DocumentId::new(),
            metadata: DocumentMetadata::new(name),
            format_version: 1,
            global_settings: GlobalSettings::default(),
            pages: Vec::new(),
            shared_components: BTreeMap::new(),
            resources: BTreeMap::new(),
            styles: BTreeMap::new(),
        }
    }

    /// Adds a new page to the document.
    pub fn add_page(&mut self, name: impl Into<String>) -> PageId {
        let page = Page::new(name);
        let id = page.id;

        self.pages.push(page);

        id
    }

    /// Returns a page by its identifier.
    pub fn get_page(&self, id: PageId) -> Option<&Page> {
        self.pages.iter().find(|page| page.id == id)
    }

    /// Returns a mutable page by its identifier.
    pub fn get_page_mut(&mut self, id: PageId) -> Option<&mut Page> {
        self.pages.iter_mut().find(|page| page.id == id)
    }

    /// Removes a page and returns it.
    pub fn remove_page(&mut self, id: PageId) -> Option<Page> {
        let index = self.pages.iter().position(|page| page.id == id)?;

        Some(self.pages.remove(index))
    }

    /// Moves a page to a new position.
    ///
    /// The new index represents the final position after the move.
    /// Returns false if the page does not exist or the index is invalid.
    pub fn move_page(&mut self, id: PageId, new_index: usize) -> bool {
        let Some(old_index) = self.pages.iter().position(|page| page.id == id) else {
            return false;
        };

        if new_index >= self.pages.len() {
            return false;
        }

        let page = self.pages.remove(old_index);
        self.pages.insert(new_index, page);

        true
    }

    /// Adds a shared component definition.
    ///
    /// Rejects definitions whose identifiers already exist.
    #[allow(clippy::result_large_err)]
    pub fn add_component_definition(
        &mut self,
        definition: ComponentDefinition,
    ) -> Result<ComponentDefinitionId, ComponentDefinition> {
        let id = definition.id;

        if self.shared_components.contains_key(&id) {
            return Err(definition);
        }

        self.shared_components.insert(id, definition);

        Ok(id)
    }

    /// Returns a shared component definition by its identifier.
    pub fn get_component_definition(
        &self,
        id: ComponentDefinitionId,
    ) -> Option<&ComponentDefinition> {
        self.shared_components.get(&id)
    }

    /// Returns a mutable shared component definition.
    pub fn get_component_definition_mut(
        &mut self,
        id: ComponentDefinitionId,
    ) -> Option<&mut ComponentDefinition> {
        self.shared_components.get_mut(&id)
    }

    /// Adds a resource to the document.
    ///
    /// Rejects resources whose identifiers already exist.
    pub fn add_resource(&mut self, resource: Resource) -> Result<ResourceId, Resource> {
        let id = resource.id;

        if self.resources.contains_key(&id) {
            return Err(resource);
        }

        self.resources.insert(id, resource);

        Ok(id)
    }

    /// Returns a resource by its identifier.
    pub fn get_resource(&self, id: ResourceId) -> Option<&Resource> {
        self.resources.get(&id)
    }

    /// Returns a mutable resource by its identifier.
    pub fn get_resource_mut(&mut self, id: ResourceId) -> Option<&mut Resource> {
        self.resources.get_mut(&id)
    }

    /// Adds a shared style to the document.
    ///
    /// Rejects styles whose identifiers already exist.
    pub fn add_style(&mut self, style: Style) -> Result<StyleId, Style> {
        let id = style.id;

        if self.styles.contains_key(&id) {
            return Err(style);
        }

        self.styles.insert(id, style);

        Ok(id)
    }

    /// Returns a style by its identifier.
    pub fn get_style(&self, id: StyleId) -> Option<&Style> {
        self.styles.get(&id)
    }

    /// Returns a mutable style by its identifier.
    pub fn get_style_mut(&mut self, id: StyleId) -> Option<&mut Style> {
        self.styles.get_mut(&id)
    }
}
