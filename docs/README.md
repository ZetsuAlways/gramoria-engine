# Gramoria documentation pack

This folder contains the initial project documentation baseline.

## Included documents

-   `PROJECT_BRIEF.md` --- vision, scope, and success condition.
-   `REQUIREMENTS.md` --- project-level requirements and gameplay gate.
-   `ARCHITECTURE.md` --- architecture baseline supplied for this
    project.
-   `ROADMAP.md` --- milestones and acceptance criteria.
-   `DECISIONS.md` --- decision register.
-   `BUILD_AND_TEST.md` --- observed toolchain and build/test commands.
-   `CODING_STANDARDS.md` --- initial implementation conventions.
-   `testing/TEST_STRATEGY.md` --- test layers and milestone gates.
-   `testing/GPU_COMPATIBILITY.md` --- observed GPU inventory and
    pending checks.
-   `development/CHANGELOG.md` --- initial documentation history.
-   `development/KNOWN_ISSUES.md` --- open and unverified items.
-   `development/MILESTONE_LOG.md` --- evidence-based progress record.

## Installation

Extract the archive into the repository root and merge the included
`docs/` directory with any existing documentation. The architecture
source is included as `docs/ARCHITECTURE.md`.

If your repository already contains a newer `ARCHITECTURE.md`, compare
before overwriting it. Keep historical architecture snapshots in version
control.

## Status vocabulary

-   **Implemented / Passed:** behavior exists and the stated test was
    run successfully.
-   **Planned:** intended but not implemented.
-   **Unverified:** not yet tested on the actual target environment.
-   **Proposed:** candidate decision that still requires prototype
    validation.
