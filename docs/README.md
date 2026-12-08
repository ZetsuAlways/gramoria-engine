# Documentation Index

This directory contains the project brief, requirements, architecture, implementation guidance, milestone plan, and verification records for Gramoria. The mandatory repository-wide rules are maintained in the root [RULES.md](../RULES.md).

## Start here

1. [Project rules](../RULES.md) — mandatory naming, structure, coding, testing, and workflow rules.
2. [Project brief](PROJECT_BRIEF.md) — project vision, scope, and success condition.
3. [Requirements](REQUIREMENTS.md) — normative project requirements.
4. [Architecture](ARCHITECTURE.md) — runtime ownership, subsystem boundaries, and technical design.
5. [Architecture decisions](DECISIONS.md) — accepted and proposed decisions.
6. [Roadmap](ROADMAP.md) — milestone sequence and acceptance criteria.
7. [Build and test](BUILD_AND_TEST.md) — toolchain, build commands, and evidence policy.
8. [Coding standards](CODING_STANDARDS.md) — language-specific code-quality conventions.
9. [Contributing](CONTRIBUTING.md) — contribution and review workflow.

## System design notes

These documents describe intended responsibilities and boundaries. They are design guidance, not evidence that the systems have been implemented.

- [Engine core](systems/ENGINE_CORE.md)
- [Platform backend](systems/PLATFORM.md)
- [Vulkan renderer](systems/RENDERER.md)
- [Asset pipeline](systems/ASSET_PIPELINE.md)
- [Gameplay systems](systems/GAMEPLAY.md)

## Testing records

- [Test strategy](testing/TEST_STRATEGY.md) — unit, integration, and hardware test layers.
- [GPU compatibility](testing/GPU_COMPATIBILITY.md) — observed adapter inventory and unverified presentation requirements.

## Development records

- [Changelog](development/CHANGELOG.md) — project-level milestones and documentation changes.
- [Known issues](development/KNOWN_ISSUES.md) — unresolved and unverified items.
- [Milestone log](development/MILESTONE_LOG.md) — evidence-based progress tracking.

## Status vocabulary

- **Implemented / Passed:** implementation exists and the stated verification was actually run successfully.
- **Planned:** intended work that has not been implemented.
- **Proposed:** a candidate technical decision that still requires validation or approval.
- **Unverified:** evidence is not yet available for the stated behavior.
- **Blocked:** work must wait for a prerequisite or milestone gate.

The Git repository is the source of truth. Update the relevant documentation when implementation, architecture, build procedures, or verified milestone status changes.
