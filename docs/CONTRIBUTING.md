# Contributing to Gramoria

Thank you for taking an interest in Gramoria.

Gramoria is a custom 3D engine and Action RPG project. The engine is the primary engineering product; the RPG is its first substantial application. Contributions must preserve the project's architecture and incremental development workflow.

## 1. Before making a change

1. Read the root [Project Rules](../RULES.md). They are the mandatory source for naming, directory layout, code conventions, formatting, testing, and Git workflow.
2. Read the [Project Brief](PROJECT_BRIEF.md) to understand the project goals and constraints.
3. Read the [Architecture](ARCHITECTURE.md) and [Architecture Decision Records](DECISIONS.md) before changing subsystem boundaries or technical direction.
4. Follow the [Coding Standards](CODING_STANDARDS.md) for language-specific implementation guidance.
5. Check the [Build and Test Guide](BUILD_AND_TEST.md) for the supported development environment and verification commands.
6. Check existing issues and current work to avoid duplicating effort.

The repository and its documentation are the project's source of truth. If local work is not pushed yet, make sure it is preserved before synchronizing or replacing files.

## 2. Architecture boundaries

The following decisions are authoritative unless changed through a documented architecture decision:

- Rust owns the primary engine runtime, Vulkan renderer, scene, asset runtime, and gameplay systems.
- Vulkan is used directly through Rust's `ash` bindings. Do not introduce `wgpu`.
- The initial Windows platform backend uses native Win32 APIs implemented in C, exposed to Rust through a narrow C ABI. Do not introduce SDL3 or GLFW into this backend.
- C++ is reserved for standalone native development tools, beginning with `assetc`. Do not add C++ to the per-frame runtime path.
- The initial graphics baseline is Vulkan 1.1. Query the actual physical device, driver, extensions, features, queues, and surface support before relying on capabilities.
- GLSL shaders are compiled to SPIR-V.
- Cargo manages the Rust workspace; the Cargo `cc` crate is used to compile native C; CMake manages standalone C++ tools.
- The initial development target is Windows x64 with the selected GNU/UCRT64 toolchain. Keep future portability in mind without adding speculative platform abstractions.

Do not begin RPG gameplay work until the engine can create a native window and Vulkan surface, select a compatible GPU and queues, and present a deterministic frame.

## 3. Scope and implementation approach

- Prefer small, focused changes that can be built and reviewed independently.
- Inspect the existing code and conventions before changing a subsystem.
- Avoid premature abstractions, broad frameworks, custom allocators, render graphs, and optimization without a demonstrated requirement.
- Keep engine code, game code, tools, and assets in their intended boundaries.
- Explain the purpose, design, dependencies, trade-offs, and acceptance criteria before introducing a major subsystem or dependency.
- Do not silently change an accepted architecture decision. Propose the alternatives and consequences, then record an approved change in `DECISIONS.md`.

## 4. Rust, C, and C++ requirements

### Rust

- Format Rust code with `cargo fmt`.
- Avoid unnecessary `unsafe`; isolate unavoidable unsafe operations.
- Add a nearby `// SAFETY:` comment for every unsafe block, documenting the invariant that makes the operation valid.
- Use typed errors at subsystem boundaries.
- Keep raw Win32 and Vulkan handles out of gameplay-facing APIs.
- Make ownership and GPU resource lifetimes explicit.

### C and the Rust FFI

- Keep the C ABI narrow and stable.
- Use fixed-width integer types in shared structures and match them with Rust `#[repr(C)]` definitions.
- Document ownership, null handling, error reporting, and thread requirements for exported functions.
- Do not pass Rust-owned strings, vectors, or complex Rust objects directly across the ABI.
- Keep Win32-specific types inside the native platform boundary.

### C++

- Keep C++ code in standalone development tools.
- Do not call C++ code from the per-frame runtime path.
- Use CMake and provide clear command-line behavior and deterministic outputs where applicable.

## 5. Dependencies

Before adding a dependency, document:

- The concrete problem it solves and why it belongs in this project.
- Reasonable alternatives, including using the standard library or existing project code.
- Its license and relevant obligations.
- Windows x64 build implications and any impact on future platforms.
- Whether it introduces an abstraction that hides low-level behavior the project intends to control.

Do not add a major dependency only for convenience.

## 6. Build and verification

The initial development environment is Windows x64 with the GNU/UCRT64 toolchain. From the repository root, run the checks relevant to your change:

```powershell
cargo check --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Not every command will be applicable at every early milestone. If a command cannot run, report that clearly and include the reason. Do not describe an unrun check as passed.

For native C or C++ changes, also verify the relevant native build path and confirm which compiler Cargo or CMake selected. For Vulkan changes, record the device/driver context and relevant validation-layer output. A successful `vulkaninfo --summary` does not by itself prove Win32 surface presentation or swapchain support.

See [Build and Test](BUILD_AND_TEST.md) for the detailed environment record and evidence policy.

## 7. Vulkan correctness

- Query extensions and features before enabling them.
- Check Vulkan calls that can fail and handle expected status results explicitly.
- Keep instance, device, surface, swapchain, command, and synchronization lifetimes clear.
- Never destroy a resource while submitted GPU work may still reference it.
- Track the acquired swapchain image index separately from the frame-in-flight index.
- Treat validation errors in milestone test paths as blockers until understood and resolved.

## 8. Documentation

Update documentation when a change affects project behavior, build instructions, architecture, requirements, known issues, or milestone status.

Architectural changes must be recorded in `DECISIONS.md` with the context, alternatives, decision, consequences, and status. Record test evidence accurately, including commands, environment, results, and limitations.

## 9. Git changes and review

- Keep each commit focused on one coherent change.
- Use a clear commit message describing the change.
- Do not commit build output, temporary compiler probes, or generated SPIR-V unless repository policy explicitly requires it.
- Before submitting a pull request, summarize the motivation, important design choices, files changed, verification performed, and known limitations.
- Link related issues when applicable and keep the proposed change limited to its stated scope.

For bug reports, include reproducible steps, expected and actual behavior, relevant logs, environment details, and GPU/driver information when the issue involves Vulkan.

## 10. Project priorities

The current priority is to establish a reliable engine foundation: native windowing and input, Vulkan initialization, compatible device and queue selection, surface/swapchain creation, and deterministic presentation. Work should support these milestones before expanding into RPG gameplay.
