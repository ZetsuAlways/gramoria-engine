# Requirements

**Status:** Initial baseline  
**Date:** 2026-12-07

This document records project-level requirements. Implementation status and test evidence are tracked separately in [Milestone Log](development/MILESTONE_LOG.md) and [Known Issues](development/KNOWN_ISSUES.md).

Requirement priorities:
- **Must:** Required by the current project scope or milestone gate.
- **Should:** Desired, but may be deferred with a documented reason.
- **Could:** Optional future capability.

## 1. Architecture

| ID | Requirement | Priority |
|---|---|---|
| REQ-ARCH-001 | The project must use a custom engine, not an existing game engine. | Must |
| REQ-ARCH-002 | Rust owns the primary engine runtime and gameplay systems. | Must |
| REQ-ARCH-003 | C owns the initial native Win32 platform backend behind a narrow C ABI. | Must |
| REQ-ARCH-004 | C++ is restricted to standalone development tools unless a new ADR approves otherwise. | Must |
| REQ-ARCH-005 | Engine code, game code, tools, native code, and assets must have clear boundaries. | Must |
| REQ-ARCH-006 | Keep the initial engine as a modular monolith; split modules/crates only when justified. | Must |

## 2. Platform

| ID | Requirement | Priority |
|---|---|---|
| REQ-PLAT-001 | The first development target is Windows x64. | Must |
| REQ-PLAT-002 | Initial windowing and event handling use Win32 APIs directly from C. | Must |
| REQ-PLAT-003 | Window/message-pump ownership and thread rules must be documented. | Must |
| REQ-PLAT-004 | Platform APIs exposed to Rust use fixed-layout C ABI types and explicit ownership. | Must |
| REQ-PLAT-005 | Linux may be added later through a separate platform backend. | Should |

## 3. Graphics

| ID | Requirement | Priority |
|---|---|---|
| REQ-GFX-001 | Use Vulkan directly through `ash`; do not use `wgpu`. | Must |
| REQ-GFX-002 | Vulkan 1.1 is the proposed initial runtime baseline and must be validated through a prototype before being treated as verified. | Must |
| REQ-GFX-003 | Query loader/device API versions, extensions, features, queues, and surface capabilities. | Must |
| REQ-GFX-004 | Verify device-level `VK_KHR_swapchain` and actual Win32 presentation support. | Must |
| REQ-GFX-005 | Compile GLSL shaders to SPIR-V. | Must |
| REQ-GFX-006 | Present a deterministic clear-only frame before advancing to scene rendering. | Must |
| REQ-GFX-007 | Enable optional/newer Vulkan features only after querying support. | Must |
| REQ-GFX-008 | GPU resource lifetime and synchronization must be explicit. | Must |

## 4. Build and quality

| ID | Requirement | Priority |
|---|---|---|
| REQ-BUILD-001 | Cargo manages the Rust workspace. | Must |
| REQ-BUILD-002 | The `cc` crate compiles native C from Cargo build scripts. | Must |
| REQ-BUILD-003 | CMake builds standalone C++ tools. | Must |
| REQ-QUAL-001 | Changes should be small and compilable. | Must |
| REQ-QUAL-002 | A build or test must not be reported as passed unless it was run. | Must |
| REQ-QUAL-003 | New dependencies require purpose, trade-off, alternative, license, and platform-impact review. | Must |
| REQ-QUAL-004 | Milestone acceptance criteria and test evidence must be recorded. | Must |

## 5. Gameplay gate

RPG gameplay implementation is blocked until all of the following are verified:

1. A Win32 Vulkan surface can be created.
2. A compatible physical device is selected.
3. Graphics and presentation queue support is confirmed for that surface.
4. A swapchain can be created.
5. A deterministic frame can be presented.
6. The milestone test path has no unresolved Vulkan validation errors.

This gate prevents gameplay systems from being built on an unverified rendering foundation.
