# Gramoria

Gramoria is a custom 3D engine and Action RPG project. The engine is the primary engineering product; the RPG will be developed on top of it after the engine foundation is stable.

This project is built from the ground up. It does not use an existing game engine such as Unity, Unreal Engine, Godot, Bevy, or Fyrox.

## Current technical direction

- **Runtime and game logic:** Rust
- **Graphics API:** Vulkan directly through Rust `ash` bindings
- **Initial platform backend:** Native Win32 APIs implemented in C behind a narrow C ABI
- **Native development tools:** Standalone C++ tools, beginning with the planned `assetc`
- **Shaders:** GLSL compiled to SPIR-V
- **Build:** Cargo for the Rust workspace, the `cc` crate for native C compilation, and CMake for standalone C++ tools
- **Initial target:** Windows x64 with the GNU/UCRT64 toolchain

Vulkan 1.1 is the proposed initial runtime baseline. Device capabilities and presentation support must be queried from the actual driver and physical device.

## Project status

The repository currently contains a minimal Rust workspace and the initial project documentation. Environment inventory and a basic Win32 C compiler probe have been reported. Native engine windowing, Vulkan surface creation, swapchain creation, and frame presentation are not yet verified.

The current milestone is M0 (development environment). See the [roadmap](docs/ROADMAP.md) and [milestone log](docs/development/MILESTONE_LOG.md) for status and evidence.

## Documentation

Start with these documents:

- [Project rules](RULES.md) — mandatory naming, structure, coding, testing, and workflow rules
- [Project brief](docs/PROJECT_BRIEF.md) — vision, scope, and initial success condition
- [Requirements](docs/REQUIREMENTS.md) — project-level requirements
- [Architecture](docs/ARCHITECTURE.md) — subsystem boundaries and technical design
- [Architecture decisions](docs/DECISIONS.md) — accepted and proposed decisions
- [Roadmap](docs/ROADMAP.md) — milestones and acceptance criteria
- [Build and test guide](docs/BUILD_AND_TEST.md) — development environment and verification
- [Coding standards](docs/CODING_STANDARDS.md) — language-specific implementation conventions
- [Contributing guide](docs/CONTRIBUTING.md) — contribution workflow
- [Documentation index](docs/README.md) — complete documentation map

The root [.editorconfig](.editorconfig) defines shared editor whitespace and line-ending defaults.

## Development principle

Work proceeds in small, buildable milestones. Architecture changes are documented before implementation, hardware capabilities are verified rather than assumed, and tests are recorded only after they have actually run.

RPG gameplay remains blocked until the engine can create a Win32 Vulkan surface, select a compatible GPU and queues, create a swapchain, and present a deterministic frame.

## License

This project is licensed under the [MIT License](LICENSE).
