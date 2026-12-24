# Morivis UI Engine — Architecture

**Document status:** Draft  
**Project:** Morivis UI Engine (MoriUiEnd)

## 1. Overview

Morivis UI Engine is designed as a modular UI engine for building native desktop application interfaces.

Its architecture should separate interface description, document representation, layout calculation, rendering, interaction handling, and application execution.

The main architectural objective is to keep the engine extensible without tightly coupling its subsystems.

## 2. Architectural Principles

- **Modularity:** each subsystem has a clearly defined responsibility.
- **Separation of concerns:** parsing, document management, layout, rendering, and runtime execution remain distinct.
- **Extensibility:** custom components and future integrations should not require rewriting the engine core.
- **Consistency:** visual editing, code editing, preview, and standalone execution should operate on the same underlying UI document model.
- **Predictability:** subsystem interfaces and data structures should be explicit and documented.
- **Portability:** platform-specific functionality should be isolated behind appropriate abstractions.

## 3. Conceptual Subsystems

The following subsystems represent the current architectural direction. Their exact boundaries and implementation details remain open for further design.

### 3.1 Core

Provides foundational engine types, shared interfaces, common data structures, and lifecycle abstractions.

### 3.2 UI Document Model

Represents the structure of an application interface independently of how it is edited or displayed.

The document model is intended to be shared by:

- Visual Editor.
- Code Editor.
- Preview Runtime.
- Standalone Application Runtime.

This is the central integration point between editing and execution.

### 3.3 MORUI Parser

Responsible for reading `.morui` files and converting their contents into the internal UI document representation.

Expected responsibilities:

- Syntax analysis.
- Validation.
- Error reporting with source locations.
- Conversion into the document model.

### 3.4 Component System

Manages UI components and their properties, hierarchy, lifecycle, and interactions.

Planned component categories:

- Core Components.
- Custom Components implemented in Rust.
- Community Components.

The component system should provide a consistent integration contract.

### 3.5 Layout System

Calculates component sizes and positions based on available space, layout constraints, and responsive rules.

Potential capabilities include:

- Horizontal and vertical layouts.
- Alignment and spacing.
- Containers and nesting.
- Responsive behavior.
- Size constraints.

The final layout model remains to be designed.

### 3.6 Rendering System

Transforms the UI document and calculated layout into visible interface output.

The rendering architecture should account for:

- 2D graphics.
- Text rendering.
- Images and other visual resources.
- Clipping and compositing.
- GPU acceleration.
- Platform integration.

The rendering backend has not yet been selected. Vulkan is one candidate under consideration, not a confirmed requirement.

### 3.7 Event and Interaction System

Handles input and interaction events, including:

- Mouse and pointer input.
- Keyboard input.
- Focus management.
- Component interactions.
- Event propagation.

Its design should support both built-in and custom components.

### 3.8 Animation System

Provides reusable mechanisms for interface transitions and animated component properties.

Potential capabilities:

- Transitions.
- Timelines.
- Easing functions.
- State-driven animations.
- Reduced-motion support.

### 3.9 Text System

Provides text measurement, shaping, font management, and text layout.

It should integrate with both the layout and rendering systems.

### 3.10 Runtime

Responsible for executing an application interface.

The project intends to use a consistent runtime implementation for:

- Embedded Preview.
- Separate Preview Window.
- Standalone Applications.

Preview and final application execution should not use different implementations of component behavior or rendering.

### 3.11 Editor Integration

MUE is intended to support multiple external code editors through dedicated integrations.

Planned capabilities include:

- MORUI syntax highlighting.
- Code editing and language support.
- Diagnostics and validation.
- Code completion and navigation.
- Build and run commands.
- Preview integration.

Visual programming and graphical interface construction are planned for MUEA, a separate graphical application built using MUE.

All integrations should use the same underlying MORUI language tooling and UI Document Model.

### 3.12 Build and Export System

Responsible for transforming a project into an executable application.

Planned build concepts:

- Development Build.
- Debug Build.
- Release Build.
- Standalone Export.

Generated applications should include the required runtime components and should not require users to install Morivis Runtime separately.

## 4. High-Level Data Flow

The conceptual application flow:

```text
.morui Source
      |
      v
MORUI Parser
      |
      v
UI Document Model
      |
      +----------------------+
      |                      |
      v                      v
Visual Editor           Code Editor
      |                      |
      +----------+-----------+
                 |
                 v
          UI Document Model
                 |
                 v
            Layout System
                 |
                 v
          Rendering System
                 |
                 v
             Application
```

The runtime also integrates the component, event, animation, and text systems.

## 5. Custom Component Integration

Developers should be able to implement custom UI components in Rust and expose them to `.morui` projects.

The integration design should eventually define:

- Component registration.
- Property declarations and validation.
- Rendering integration.
- Event handling.
- Lifecycle behavior.
- Editor metadata.
- Serialization and deserialization.

The exact component API is not finalized.

## 6. Preview and Standalone Execution

The preview environment and standalone application runtime should share the same underlying engine behavior.

This is intended to minimize differences between what developers see in the editor and what users receive in the exported application.

## 7. Future Architectural Decisions

The following topics require dedicated design work:

- Rendering backend selection.
- Platform abstraction strategy.
- UI Document Model and AST representation.
- MORUI grammar and parser implementation.
- Layout algorithm.
- Component lifecycle and registration API.
- Resource and asset management.
- Runtime initialization and shutdown.
- Build and packaging strategy.
- Plugin and community component integration.

## 8. Current Status

This document describes the proposed architecture, not a completed implementation.

Subsystem boundaries, public APIs, and implementation details may change as the project develops.