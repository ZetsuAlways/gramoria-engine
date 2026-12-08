# Changelog

## 2026-12-08 — Safe platform wrapper foundation

- Added `engine-platform` to the Cargo workspace and connected it to `engine-platform-sys`.
- Added thread-affine window ownership, typed event decoding, native error reporting, borrowed Win32 handles, and explicit destruction.
- Added unit tests for event decoding; compilation and test execution are still pending on Windows x64 GNU.
- Marked Cargo.lock regeneration as pending so the committed lockfile captures the newly added workspace crates and resolved native build dependency graph.
- Recorded initial DPI sizing and thread-wide `WM_QUIT` behavior as issues to verify before expanding platform lifecycle support.


## 2026-12-08

### Architecture and game-content direction

- Added accepted modular-monolith and data-driven game-content guidance to the architecture decision register.
- Clarified engine/game dependency direction and the boundary between generic engine facilities and RPG-specific schemas.
- Added requirements and roadmap criteria for stable asset identifiers, explicit references, validation, versioning, and source-versus-cooked data.
- Left the game-definition serialization format undecided pending concrete authoring and runtime requirements.


This file records notable project-level milestones, architecture changes, and documentation updates. It is not a substitute for the detailed milestone evidence log.

## 2026-12-07 — Repository and documentation baseline

- Recorded the custom-engine project vision and technical constraints.
- Established the initial requirements and M0–M8 roadmap.
- Indexed accepted architecture decisions and the proposed Vulkan 1.1 baseline.
- Recorded the Windows x64 GNU/UCRT64 development environment.
- Recorded the reported G++ 16.2.0 availability and successful minimal Win32 C compile/link probe.
- Kept actual Vulkan Win32 surface and presentation support marked unverified.

## 2026-12-07 — Repository contribution and documentation cleanup

- Added the MIT license with the approved copyright notice.
- Added contribution guidelines aligned with the architecture and coding standards.
- Added the root project overview and documentation index.
- Added initial system design notes for engine core, platform, renderer, asset pipeline, and gameplay.
- Reformatted requirements and roadmap for consistent Markdown rendering.
- Synchronized milestone, known-issue, build, and test documentation without claiming unverified runtime behavior.

## 2026-12-08 — Project rules and editor configuration

- Added root RULES.md as the authoritative repository-wide engineering and naming convention.
- Defined file, directory, identifier, Rust, C, C++, shader, and asset naming rules.
- Consolidated architecture boundaries, FFI safety, Vulkan correctness, dependency review, testing evidence, and Git workflow requirements.
- Added root .editorconfig for UTF-8, LF line endings, final newlines, whitespace cleanup, and language-appropriate indentation.
- Linked the rules from the root README, documentation index, contributing guide, and coding standards.
