# Milestone Log

## M0 --- Environment and workspace

**Status:** In progress

### Evidence recorded

-   [x] Rust workspace created with `engine` library and `game` binary
    crates.
-   [x] `cargo check --workspace` succeeded.
-   [x] Rust stable toolchain `1.100.1` and target
    `x86_64-pc-windows-gnu` reported.
-   [x] UCRT64 GCC path found.
-   [x] GCC target triple reported as `x86_64-w64-mingw32`.
-   [x] UCRT64 G++ path found; version `16.2.0` reported.
-   [x] CMake `4.5.1` and Git `2.56.1.windows.1` reported.
-   [x] Vulkan SDK/loader summary completed; NVIDIA MX130 and Intel UHD
    620 enumerated.
-   [x] Minimal Win32 C probe compiled with GCC and linked against
    `user32`.

### Remaining

-   [ ] Confirm initial Git commit exists.
-   [ ] Verify the Cargo `cc` build script uses the intended UCRT64
    compiler.
-   [ ] Verify device-level swapchain support and Win32 surface
    presentation.
-   [ ] Confirm runtime behavior of the minimal Win32 probe if not
    already visually confirmed.

### Exit decision

M0 is not complete until the remaining environment/repository checks are
either completed or explicitly accepted as deferred with a recorded
reason.

## M1 and later

No implementation evidence recorded yet. Use `ROADMAP.md` for acceptance
criteria. Do not mark future milestones complete until tested.
