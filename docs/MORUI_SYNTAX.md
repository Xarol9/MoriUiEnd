# MORUI — UI Description Language

**Document status:** Draft  
**File extension:** `.morui`  
**Project:** Morivis UI Engine

## 1. Overview

MORUI is the planned declarative interface description language of Morivis UI Engine.

Its purpose is to describe application windows, UI components, properties, layouts, and interface behavior in a readable and structured format.

The language should be understandable to both humans and AI systems while remaining predictable and unambiguous for a parser implemented in Rust.

The final syntax and grammar have not yet been defined.

## 2. Design Goals

MORUI should follow these principles:

1. **Readability:** code should be easy to understand without extensive documentation.
2. **Consistency:** similar concepts should use consistent syntax.
3. **Explicit structure:** component hierarchy and property ownership should be clear.
4. **Predictable parsing:** syntax should avoid ambiguous interpretations.
5. **AI compatibility:** common interface structures should be easy for AI tools to generate and modify.
6. **Extensibility:** future language features should not require breaking the entire syntax.
7. **Low complexity:** simple interfaces should not require excessive boilerplate.

## 3. Preliminary Syntax Example

The following example illustrates the intended direction. It is not a finalized or executable MORUI specification.

```text
Project:
    Name: My Application
    Language: en-US

Window:
    Title: My Application
    Width: 900
    Height: 600

    Column:
        Spacing: 12

        Text:
            Content: Welcome

        Button:
            Name: StartButton
            Text: Start
```

The example demonstrates:

- Named properties.
- Indentation-based hierarchy.
- Readable component declarations.
- Nested UI structures.
- Explicit property values.

## 4. Project Structure

A MORUI project should eventually support a clear organization of interface descriptions and resources.

A possible structure:

```text
MyApplication/
├── project.morui
├── pages/
│   ├── welcome.morui
│   └── settings.morui
├── components/
│   └── custom_button.morui
├── assets/
│   ├── images/
│   └── fonts/
└── resources/
```

This structure is illustrative and remains subject to change.

## 5. Component Declaration

A component declaration should identify the component type and its properties.

For example:

```text
Button:
    Name: ConfirmButton
    Text: Confirm
    Width: 160
```

The language should support component nesting and reusable component definitions.

The final rules for naming, scoping, references, and component identity remain undecided.

## 6. Property Values

The language is expected to support several categories of values:

- Strings.
- Integers and decimal numbers.
- Boolean values.
- Colors.
- Dimensions.
- Enumerated values.
- Resource references.
- Expressions or bindings, if adopted.

The exact literal syntax and type system require further specification.

## 7. Layout Description

MORUI should provide readable ways to describe component arrangement.

Potential layout concepts:

- Horizontal and vertical containers.
- Alignment.
- Spacing.
- Padding and margins.
- Fixed and flexible dimensions.
- Responsive constraints.

These are planned language capabilities, not finalized syntax.

## 8. Events and Behavior

MORUI should eventually provide a consistent way to associate interface events with application logic.

For example, a button may trigger an action implemented in Rust.

The exact event-binding syntax and execution model have not yet been decided.

## 9. Rust Integration

Rust is intended to provide custom application logic and custom UI components.

The language should support integration with registered Rust functionality without forcing every interface author to write Rust code.

The exact boundary between declarative UI definitions and Rust logic requires further design.

## 10. Validation and Diagnostics

The parser and validation system should provide useful diagnostics.

A diagnostic should ideally include:

- Error category.
- Description.
- File path.
- Line and column.
- Explanation.
- Suggested correction, when possible.

Warnings should distinguish non-critical issues from syntax or semantic errors.

## 11. Parser Design Requirements

The MORUI parser will be implemented in Rust.

Its design should account for:

- Deterministic parsing.
- Explicit grammar rules.
- Clear error recovery.
- Source location tracking.
- Semantic validation.
- Version compatibility.

The implementation should avoid relying on fragile text substitutions or informal parsing rules.

## 12. Open Language Design Questions

The following decisions remain open:

- Indentation-based syntax versus explicit block delimiters.
- Case sensitivity.
- Property naming conventions.
- Comments and documentation syntax.
- String escaping and multiline strings.
- Component identity and references.
- Reusable component definitions.
- Imports and modules.
- Expressions and data binding.
- Conditional rendering and repetition.
- Event binding.
- Language versioning.
- Formatting rules.

## 13. Current Status

MORUI is a planned language and is not yet implemented.

This document records the current design direction and should evolve alongside parser development and language specification work.