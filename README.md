# Morivis UI Engine (MUE)

**A Rust-based UI engine and development toolchain for building native desktop applications.**

Morivis UI Engine (MUE) is an experimental project focused on making desktop application development more accessible through a human-readable UI description language, reusable components, and an extensible Rust-based architecture.

The long-term goal is to provide developers with the freedom to build application interfaces using code, editor integrations, and a shared development toolchain.

> **Project status:** Early development. The Document Model and its persistence infrastructure are implemented. The `.morui` language, compiler pipeline, rendering system, and editor integrations are under development or planning.

---

## Vision

MUE aims to provide a common foundation for designing, building, previewing, and running native desktop applications.

The project is built around several ideas:

- A declarative UI description language (`.morui`).
- A reusable and extensible component system.
- Custom components and application logic written in Rust.
- Editor integrations for different development environments.
- Preview and application build tooling.
- Documentation designed for both developers and AI-assisted workflows.

## Project Components

MUE is the engine and toolchain. It is separate from **Morivis UI Engine Applications (MUEA)**, which is a planned graphical application built using MUE.

| Project | Purpose |
|---|---|
| **MUE** | Core engine, document model, language tooling, compiler, and editor integrations. |
| **MUEA** | A graphical application for creating applications with visual and code-based workflows. |

Visual programming is planned for MUEA, not for the editor plugins.

MUE integrations are intended to provide code editing, language support, diagnostics, build/run tooling, and application preview.

## Current Implementation

The following functionality has already been implemented in the Rust workspace.

### Document Model

The `morivis-document` crate provides the foundation for representing UI projects.

Implemented capabilities include:

- Document and page management.
- Component nodes and shared component definitions.
- Component instances and reusable definitions.
- Resources and styles.
- Document and page settings.
- UUID-based identifiers.
- Component resolution.
- Structural and integrity validation.

The Document Model is independent of the eventual `.morui` source syntax.

### Validation

The validation system checks document integrity and structural constraints.

It includes:

- Component tree depth limits.
- Shared component reference validation.
- Recursive definition expansion limits.
- Property depth limits.
- Validation reports with structured errors.

### Loading and Saving

The document persistence infrastructure includes:

- Loading from paths, byte buffers, and readers.
- File size and JSON depth limits.
- Document validation during loading.
- Atomic file saving.
- Validation before a loaded document is returned.
- Failed loads do not return partially loaded documents.
- Explicit handling of uncertain durability after a committed save.

### Document Lifecycle

The lifecycle system tracks document state and revisions.

Supported states include:

- Clean
- Modified
- Loading
- Saving
- Autosaving
- Recovering
- Migrating
- Error

### Backup and Recovery

The persistence infrastructure also includes:

- Document backup creation and discovery.
- Backup validation and restoration.
- Autosave snapshot creation.
- Configurable snapshot retention.
- Startup recovery discovery.
- Backup restoration after validation.
- Recovery reports for valid and rejected candidates.

These features establish a foundation for reliable document editing and recovery.

## Planned Features

### `.morui` Language

A human-readable declarative language for describing application interfaces.

Planned language tooling:

- Lexer.
- Parser.
- Syntax validation.
- Document Model integration.
- Compiler pipeline.
- Editor language support.

### Component System

The planned component ecosystem includes:

- Built-in components.
- Custom components written in Rust.
- Reusable shared components.
- Community-created components.

### Developer Tooling

The planned toolchain includes:

- Command-line interface.
- Project creation.
- Build and run commands.
- Language Server Protocol (LSP).
- Diagnostics and code completion.
- Editor integrations, starting with Visual Studio Code.

### Preview and Runtime

Planned capabilities:

- Application preview.
- Live preview and reload.
- Responsive preview.
- Separate application windows.
- Consistent behavior between preview and standalone execution.

### MUEA

Morivis UI Engine Applications is planned as a graphical development environment built on top of MUE.

Its intended capabilities include:

- Visual interface construction.
- Code editing.
- Synchronized visual and code workflows.
- Application templates.
- Integrated preview.
- Project management.

MUEA and MUE will share the same underlying language and document infrastructure.

## Technology

| Area | Technology / Status |
|---|---|
| Core development | Rust |
| Workspace | Cargo |
| Document serialization | JSON |
| Document identifiers | UUID |
| UI description language | `.morui` — planned |
| Application logic | Rust |
| Rendering backend | Under consideration |
| Editor integration | LSP and editor-specific extensions — planned |

The rendering backend and final application execution architecture have not yet been finalized.

## Repository Structure

```text
MoriUiEnd/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── crates/
│   ├── morivis-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   └── morivis-document/
│       ├── Cargo.toml
│       ├── src/
│       │   ├── autosave/
│       │   ├── backup/
│       │   ├── loading/
│       │   ├── recovery/
│       │   ├── saving/
│       │   ├── session/
│       │   ├── validation/
│       │   ├── component.rs
│       │   ├── component_definition.rs
│       │   ├── document.rs
│       │   ├── ids.rs
│       │   ├── lib.rs
│       │   ├── lifecycle.rs
│       │   ├── metadata.rs
│       │   ├── page.rs
│       │   ├── property.rs
│       │   ├── resolver.rs
│       │   ├── resource.rs
│       │   ├── settings.rs
│       │   └── style.rs
│       └── tests/
│           ├── document_autosave.rs
│           ├── document_backups.rs
│           ├── document_loading.rs
│           ├── document_pages.rs
│           ├── document_persistence.rs
│           ├── document_restore.rs
│           ├── document_saving.rs
│           ├── document_serialization.rs
│           ├── document_validation.rs
│           ├── lifecycle.rs
│           ├── resolver.rs
│           ├── settings_resolver.rs
│           ├── shared_components.rs
│           └── startup_recovery.rs
└── docs/
    ├── ARCHITECTURE.md
    └── MORUI_SYNTAX.md
The repository structure will evolve as additional engine subsystems are implemented.

## Development Roadmap

The current development direction:

1. Complete and stabilize the Document Model and persistence APIs.
2. Design the `.morui` language specification.
3. Implement the Lexer and Parser.
4. Integrate language processing with the Document Model.
5. Develop the initial compiler and runtime foundations.
6. Build the CLI and editor tooling.
7. Develop application preview capabilities.
8. Begin work on the graphical MUEA environment.

The roadmap may change as the architecture develops.

## Development Status

MUE is in early development.

The current Rust workspace includes the core crate and the document infrastructure. The document subsystem has a growing automated test suite covering validation, lifecycle, loading, saving, backups, autosave, and recovery.

The first public Alpha release is currently targeted for **March 2027**.

This is an experimental development project. APIs and architecture may change before the first stable release.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [MORUI Syntax](docs/MORUI_SYNTAX.md)

Documentation will be expanded alongside implementation.

## License

The project license has not yet been selected.

## Repository

GitHub: https://github.com/Xarol9/MoriUiEnd

---

**Morivis UI Engine — building a foundation for native desktop application development.**
