# Morivis UI Engine

**Codename:** MoriUiEnd

Morivis UI Engine is an open-source UI engine written primarily in Rust. Its goal is to make desktop application interface development more accessible through a human-readable UI description language, reusable components, visual editing, and native application execution.

The project is designed for both developers who prefer writing code and creators who prefer visual tools.

> **Project status:** Early development. Architecture, syntax, and feature specifications are still evolving.

## Vision

The goal of Morivis UI Engine is to provide an environment where users can design, build, preview, and export application interfaces without being locked into a single development workflow.

The engine aims to combine:

- A declarative UI description language (`.morui`).
- A reusable UI component system.
- Custom components written in Rust.
- Visual and code-based editing.
- Live preview and hot reload.
- Native standalone application builds.
- An extensible architecture for future functionality.

## Core Principles

1. **Open Source** — development is public, and the project is intended to be free to use.
2. **Human-readable** — UI descriptions should be understandable without requiring extensive programming knowledge.
3. **AI-friendly** — syntax and project documentation should be structured and predictable enough for AI-assisted development.
4. **Extensible** — developers should be able to create and integrate custom components.
5. **Developer freedom** — users should be able to choose their preferred editing workflow.
6. **Native execution** — generated applications should not require a separately installed Morivis Runtime.

*The project license has not yet been selected.*

## Planned Features

### UI Description Language

The `.morui` format will describe application interfaces using a simplified, readable syntax.

### Component System

The planned component ecosystem includes:

- Core Components.
- Custom Components written in Rust.
- Community Components.

### Editor

The planned development environment will support:

- Visual Mode — drag-and-drop interface construction.
- Code Mode — direct `.morui` editing.
- Split Mode — synchronized visual and code editing.
- Custom Workspace — user-arranged panels and tools.

### Preview and Runtime

- Embedded Preview.
- Live Preview and Hot Reload.
- Responsive preview.
- Separate application window.
- Consistent rendering between preview and standalone execution.

### Application Building

The engine aims to support building and exporting standalone applications with the necessary runtime components bundled.

## Technology

| Area | Planned Technology |
|---|---|
| Core Engine | Rust |
| UI Description | `.morui` |
| Custom Logic | Rust |
| Rendering | Under consideration |
| Editor | Under development planning |
| Build System | Cargo / Rust ecosystem |

Specific rendering APIs and additional technologies have not yet been finalized.

## Repository Structure

```text
MoriUiEnd/
├── Cargo.toml
├── README.md
├── .gitignore
├── crates/
│   └── morivis-core/
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs
├── docs/
└── examples/
```

This structure is an initial foundation and may evolve as the architecture develops.

## Development Status

The project is in its initial development stage.

The first public milestone is planned as an **Alpha release**, with an approximate target of March 2027.

Release notes will document implemented functionality, changes, and known limitations.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [MORUI Syntax](docs/MORUI_SYNTAX.md)

Documentation will evolve alongside the implementation.

## Repository

GitHub: https://github.com/Xarol9/MoriUiEnd
