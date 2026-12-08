# Gramoria Project Rules

**Status:** Authoritative project rules  
**Scope:** All source code, tools, assets, documentation, build files, and repository changes.

This document defines the mandatory engineering and repository conventions for Gramoria. It complements the [Architecture](docs/ARCHITECTURE.md), [Requirements](docs/REQUIREMENTS.md), [Coding Standards](docs/CODING_STANDARDS.md), and [Contributing](docs/CONTRIBUTING.md) documents.

If a local convention conflicts with an accepted architecture decision or a requirement in this document, stop and resolve the conflict explicitly. Do not silently change the architecture.

## 1. Core principles

1. Build Gramoria as a custom 3D engine and Action RPG. Do not use an existing game engine.
2. Rust owns the primary engine runtime, renderer orchestration, scene/runtime systems, and gameplay.
3. C owns the initial native Win32 platform backend behind a narrow C ABI.
4. C++ is reserved for standalone native development tools. It must not enter the per-frame runtime path without an approved ADR.
5. Use Vulkan directly through Rust ash bindings. Do not use wgpu.
6. Do not introduce SDL3 or GLFW into the initial Win32 backend.
7. Keep the initial engine a modular monolith. Split crates, processes, or subsystems only when a concrete requirement justifies it.
8. Prefer explicit ownership, predictable behavior, testability, and readable code over cleverness or premature optimization.
9. Implement in small, buildable milestones. Do not skip milestone gates.
10. Treat repository documentation and recorded test evidence as the project source of truth.
11. Keep the engine modular with explicit boundaries; do not split modules or crates without a concrete reason.
12. Build RPG content and tunable game rules as data-driven definitions wherever practical, while keeping reusable behavior in code.

## 2. Language and communication

- Source-code identifiers, public APIs, comments, log messages, commit subjects, and technical names must be in English.
- Project documentation may be written in Indonesian or English. Use one language consistently within a document.
- Keep technical terms and API names in their conventional English form.
- Use UTF-8 for text files.
- Do not use transliterated or localized identifiers in source code.

## 3. Repository and directory layout

Use the existing repository structure. Do not create a new top-level directory when an existing area already owns that responsibility.

| Path | Responsibility |
|---|---|
| crates/ | Rust workspace crates |
| native/ | Native C/C++ source not owned directly by a Rust crate |
| tools/ | Standalone development tools, including future CMake projects |
| assets/source/ | Original, editable source assets |
| assets/cooked/ | Generated or runtime-ready assets |
| shaders/source/ | GLSL shader source |
| shaders/generated/ | Generated SPIR-V and related build outputs |
| docs/ | Project documentation |
| docs/systems/ | Subsystem design and ownership documents |
| docs/testing/ | Test plans and compatibility records |
| docs/development/ | Milestone logs, changelog, and known issues |

Directory rules:

- Use lowercase kebab-case for general directory names, for example asset-pipeline/ and test-data/.
- Rust module directories must use valid Rust module identifiers, normally snake_case, for example renderer/ and platform/.
- Keep platform-specific native code grouped by platform and subsystem, for example native/platform/win32/.
- Do not mix engine runtime code, game code, tools, source assets, generated assets, and documentation in one directory.
- Do not create empty placeholder directories unless a tracked file explains their purpose.
- Generated output belongs in build/output directories and must not be mixed with source files.

## 4. File naming

Use names that describe the file's responsibility. Avoid vague permanent names such as misc, stuff, common2, new, or temp.

| File type | Convention | Example |
|---|---|---|
| Rust source and tests | snake_case.rs | vulkan_device.rs |
| C source | snake_case.c | platform_win32.c |
| C header | snake_case.h | platform_win32.h |
| C++ source | snake_case.cpp | asset_compiler.cpp |
| C++ header | snake_case.hpp | asset_compiler.hpp |
| CMake root file | Exact CMakeLists.txt | CMakeLists.txt |
| CMake fragments | snake_case.cmake | compiler_options.cmake |
| GLSL shader | snake_case plus stage suffix | mesh.vert, mesh.frag |
| Project-level Markdown | UPPER_SNAKE_CASE.md | BUILD_AND_TEST.md |
| Markdown under docs/ | Descriptive UPPER_SNAKE_CASE.md or lower_snake_case.md | PLATFORM.md |
| TOML configuration | Conventional lowercase name | Cargo.toml |
| Editor configuration | Exact standard name | .editorconfig |
| Git ignore rules | Exact standard name | .gitignore |

Additional rules:

- Use the standard filename required by a tool when one exists.
- Do not encode temporary status in permanent filenames, such as final2, latest, or newest.
- Use suffixes only when they convey a real distinction, such as _win32, _vulkan, _test, or _bench.
- Keep file names consistent with their primary module, subsystem, or tool.

## 5. Identifier naming

### 5.1 Rust

| Item | Convention | Example |
|---|---|---|
| Crate/package | kebab-case | engine-platform-sys |
| Module and source file | snake_case | platform_window |
| Function and method | snake_case | create_window |
| Variable and parameter | snake_case | window_handle |
| Struct, enum, trait, type alias | UpperCamelCase | PlatformWindow |
| Enum variant | UpperCamelCase | WindowResized |
| Constant and immutable static | SCREAMING_SNAKE_CASE | MAX_FRAMES_IN_FLIGHT |
| Lifetime | Short lowercase identifier | 'a, 'window |
| Generic type parameter | UpperCamelCase | T, Handle |
| Feature flag | kebab-case | validation-layers |

Prefer descriptive names. Use established abbreviations only when broadly understood, such as GPU, API, ID, URI, and UTF8. Avoid unexplained abbreviations and one-letter names except for short mathematical scopes or conventional generic parameters.

### 5.2 C

- Functions and variables: snake_case.
- Struct, enum, and opaque public ABI type names: UpperCamelCase with a subsystem prefix where useful, for example PlatformWindow.
- Macros and compile-time constants: UPPER_SNAKE_CASE.
- Private helper functions should use a subsystem prefix, for example platform_.
- Exported ABI functions must use a stable, explicit subsystem prefix, for example platform_window_create.
- Avoid exported generic names such as create, init, or destroy.

### 5.3 C++

- Types, classes, structs, and enums: UpperCamelCase.
- Functions and methods: snake_case.
- Local variables and parameters: snake_case.
- Compile-time constants: UPPER_SNAKE_CASE.
- Namespaces: lowercase snake_case; use a project namespace such as gramoria.
- Keep public tool APIs small and explicit. Do not expose C++ types through the Rust C ABI.

### 5.4 Shaders and assets

- GLSL uniforms, inputs, outputs, and local variables: snake_case.
- GLSL type names follow GLSL conventions.
- Asset identifiers should be stable, descriptive, and lowercase snake_case unless the source format imposes another convention.
- Avoid spaces and ambiguous punctuation in runtime asset identifiers.
- Preserve original source filenames when required by an external asset format; document any exception.

## 6. Rust implementation rules

- Run cargo fmt and keep formatting compatible with the repository rustfmt configuration.
- Prefer safe Rust. Keep unavoidable unsafe code in small, clearly bounded modules.
- Every unsafe block must have a nearby // SAFETY: comment explaining the exact invariant that makes it valid.
- Do not add unsafe merely to bypass an ownership or API design problem.
- Use typed errors at subsystem boundaries and preserve useful lower-level error context.
- Use Result for recoverable failures; do not silently discard errors.
- Avoid unwrap() and expect() in production paths unless the invariant is documented and failure is intentionally fatal. They are acceptable in tests and tightly controlled build-time code.
- Do not use panic! as ordinary error handling.
- Keep raw Win32 and Vulkan handles out of gameplay-facing APIs.
- Prefer explicit ownership and lifetimes for windows, GPU resources, and native objects.
- Do not implement Send or Sync for thread-affine native handles unless the underlying contract proves it safe.
- Avoid unnecessary global mutable state, hidden initialization, and implicit resource destruction ordering.
- Do not introduce an ECS, service locator, plugin framework, or broad abstraction before a real use case exists.
- Keep public APIs minimal. Make implementation details private by default.

## 7. Modular and data-driven game rules

- Keep engine capabilities separate from game-specific content and rules.
- Game code may depend on engine APIs; engine code must not depend on RPG-specific schemas, identifiers, or gameplay rules.
- Prefer cohesive modules with explicit responsibilities, narrow interfaces, and clear ownership.
- Keep the modular monolith approach until a concrete ownership, testing, build, or deployment need justifies another crate or process.
- Do not introduce a plugin framework, service locator, generalized scripting VM, or large abstraction solely in anticipation of future scale.
- Represent content and tunable rules as data where practical, including definitions such as items, equipment, abilities, enemies, quests, dialogue, loot tables, and progression values.
- Runtime systems should consume validated definitions rather than hard-code individual content values or content-specific branching.
- Keep game-specific data schemas in the game layer. Engine facilities may provide generic asset loading, resource handles, validation infrastructure, and serialization support without taking ownership of RPG semantics.
- Separate editable source data from cooked/runtime data. Use stable identifiers and explicit references.
- Validate schema versions, required fields, ranges, duplicate identifiers, and missing references before runtime use.
- Keep data loading deterministic and diagnostics actionable.
- Do not select a game-definition format or custom binary format before evaluating authoring, validation, versioning, migration, and runtime needs.
- Data-driven design does not prohibit code for complex behavior. Use Rust code behind clear interfaces when behavior cannot be expressed cleanly as configuration.

## 8. C and FFI rules

- Keep the C ABI narrow, versioned where appropriate, and documented.
- Use fixed-width integer types such as uint32_t and int32_t for shared ABI fields.
- Match shared C structures with Rust #[repr(C)] definitions.
- Add compile-time C layout assertions and Rust layout tests for shared structures.
- Document ownership, lifetime, null behavior, error reporting, thread affinity, and pointer borrowing/transfer for every exported function.
- Never pass Rust String, Vec, trait objects, references, or other Rust-owned complex types directly across the ABI.
- Use explicit pointer-plus-length pairs for text and buffers.
- Define string encoding at the boundary. The current platform ABI uses UTF-8 input and performs Win32 UTF-16 conversion inside C.
- Do not allow C to retain a pointer to a Rust buffer beyond the documented call duration.
- Keep Win32-specific types and headers inside native/platform/win32/ and the low-level platform FFI crate.
- Do not expose operating-system APIs directly to game code or renderer code.
- Check all allocation and OS API results. Return explicit status/error information.
- Do not change an established ABI structure or enum silently. Update the ABI version and documentation when compatibility is affected.

## 9. C++ tool rules

- C++ code belongs in standalone tools under tools/.
- Use CMake for standalone C++ tool builds.
- Keep C++ tools out of the runtime dependency graph and per-frame execution path.
- Prefer deterministic command-line behavior, explicit input/output paths, and actionable diagnostics.
- Use modern standard C++ supported by the selected UCRT64 toolchain, but do not depend on compiler extensions without a documented reason.
- Do not introduce a C++ runtime into the engine without an approved ADR describing the boundary, ownership, build, and deployment consequences.

## 10. Vulkan and GPU rules

- Use Vulkan directly through Rust ash bindings.
- Vulkan 1.1 is the proposed initial baseline; verify loader and physical-device support at runtime.
- Query extensions, features, queues, surface capabilities, formats, and present modes before enabling or relying on them.
- Never infer GPU support from the installed Vulkan SDK version.
- Check Vulkan results and handle expected statuses such as out-of-date or suboptimal swapchains explicitly.
- Keep instance, device, surface, swapchain, image, buffer, command, and synchronization lifetimes explicit.
- Never destroy a GPU resource while submitted work may still reference it.
- Track the acquired swapchain image index separately from the frame-in-flight index.
- Use validation layers and debug utilities when available in development builds.
- Treat unresolved validation errors in milestone test paths as blockers.
- Do not add a custom GPU allocator, render graph, or advanced rendering feature before profiling or a concrete requirement justifies it.

## 11. Build, dependencies, and generated files

- Cargo manages the Rust workspace and Rust dependencies.
- The cc crate compiles native C from Cargo build scripts.
- CMake manages standalone C++ tools.
- The initial target is Windows x64 using x86_64-pc-windows-gnu and MSYS2 UCRT64.
- Keep platform-specific compiler and linker configuration explicit and documented.
- Before adding a dependency, document its purpose, alternatives, trade-offs, license, platform impact, and why existing code or the standard library is insufficient.
- Prefer established, focused libraries over large frameworks, while preserving the project's low-level ownership goals.
- Do not vendor a dependency without a specific reason and license review.
- Do not manually edit generated lockfile content. Let Cargo update Cargo.lock.
- Do not commit target/, IDE caches, temporary logs, local environment files, or other build output.
- Generated SPIR-V and cooked assets are build outputs unless a deliberate asset/release policy says otherwise.
- Keep source assets separate from generated/cooked assets.
- Do not commit secrets, credentials, personal machine paths, or machine-specific configuration.

## 12. Formatting and whitespace

The root .editorconfig is the baseline for editors that support EditorConfig.

- Text files use UTF-8, LF line endings, and a final newline.
- Use spaces, not tabs, except in files whose syntax requires tabs, for example Makefiles.
- Default indentation is four spaces.
- Follow language-native formatters for Rust, C, C++, CMake, and shaders where configured.
- Do not use whitespace alignment as a substitute for clear structure.
- Remove trailing whitespace.
- Keep lines readable; split long expressions and declarations when it improves reviewability.
- Do not reformat unrelated files in a functional change.

## 13. Comments and documentation

- Comments explain intent, invariants, ownership, safety, constraints, or non-obvious behavior. Do not narrate obvious syntax.
- Keep comments accurate when code changes. Remove stale comments.
- Public modules and APIs should have useful documentation describing behavior and important constraints.
- Document thread affinity, lifetime, units, coordinate spaces, encodings, and error behavior at subsystem boundaries.
- Use English for code comments and API documentation.
- Use Markdown headings in a logical hierarchy; do not skip heading levels without reason.
- Use relative links for files within this repository.
- Distinguish implemented behavior from planned, proposed, and unverified behavior.
- Update architecture, requirements, ADRs, build instructions, known issues, and milestone logs when the change affects them.
- Do not mark a milestone complete merely because code has been written.

## 14. Testing and verification

- Add unit tests for deterministic logic and invariants.
- Add integration tests for subsystem boundaries and lifecycle behavior.
- Add native runtime tests for OS-specific behavior that cannot be validated by Rust layout tests alone.
- Test error paths, invalid arguments, null handling, repeated calls, resource cleanup, and thread-affinity rules where applicable.
- For Vulkan, record adapter, driver, loader, extensions, and validation output relevant to the test.
- Run only checks relevant to the change, but report exactly which commands ran and their results.
- Never claim a build, test, formatter, or runtime check passed unless it was actually executed successfully.
- A successful compile does not prove runtime behavior.
- A passing FFI layout test does not prove that a native window appears or that input events work.
- Record known limitations and unverified behavior in the milestone log or known-issues document.

Recommended workspace checks:

    cargo fmt --all -- --check
    cargo check --workspace
    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings

Run native and hardware-specific verification in addition to these commands when the change requires it.

## 15. Git and change management

- Use focused branches for milestones or coherent tasks. Do not commit directly to main during active implementation.
- Keep commits small and logically complete.
- Use Conventional Commits:
  - feat(scope): add behavior
  - fix(scope): correct behavior
  - docs(scope): update documentation
  - build(scope): change build configuration
  - test(scope): add or update tests
  - refactor(scope): restructure without behavior change
  - chore(scope): maintenance
- Use lowercase kebab-case for branch names, with a short type/milestone prefix, for example work/m1-win32-window or fix/platform-event-poll.
- Do not rewrite shared branch history unless explicitly coordinated.
- Do not mix formatting-only changes with functional changes unless formatting is required for the touched code.
- Before merging, ensure the branch is based on the intended target and relevant checks pass.
- A pull request description should include purpose, design, files changed, verification, and known limitations.

## 16. Change workflow

Before implementing a subsystem or significant feature:

1. Inspect the existing source, documentation, and current branch state.
2. State the purpose and scope.
3. Describe ownership and data flow across Rust, C, C++, and GPU boundaries.
4. Identify new dependencies and explain their purpose, alternatives, trade-offs, license, and platform impact.
5. Define acceptance criteria and the tests needed to verify them.
6. Implement the smallest coherent change.
7. Run relevant format, build, test, and runtime checks.
8. Update documentation and record evidence.
9. Review the diff for accidental scope expansion, generated files, and architecture violations.

For bug fixes, reproduce or identify the failing condition before changing code whenever practical. Do not conceal a failed check; diagnose it and record the result.

## 17. Milestone gates and prohibited shortcuts

- Do not begin RPG gameplay until the renderer can create a Win32 Vulkan surface, select a compatible GPU and graphics/presentation queues, create a swapchain, and present a deterministic frame.
- Do not add a second platform abstraction or native runtime without a concrete requirement.
- Do not bypass the C ABI by calling Win32 directly from arbitrary Rust modules.
- Do not use wgpu, SDL3, or GLFW in the initial architecture.
- Do not move C++ into the runtime path without an approved ADR.
- Do not assume a device supports an extension or feature without querying it.
- Do not suppress compiler warnings, validation errors, or failing tests merely to make a milestone appear complete.
- Do not claim implementation status that exceeds the available test evidence.

## 18. Rule changes

These rules may evolve as the engine matures. A change that affects architecture, ABI compatibility, platform support, build toolchain, or milestone gates must be reviewed and recorded in DECISIONS.md or a new ADR. Update this document and related documentation in the same coherent change.

When a rule is ambiguous, prefer the existing accepted architecture and ask for clarification before introducing an irreversible design decision.
