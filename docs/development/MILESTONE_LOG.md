# Milestone Log

This log records verified progress. Planned work belongs in [Roadmap](../ROADMAP.md); unresolved verification belongs in [Known Issues](KNOWN_ISSUES.md).

## M0 — Environment and workspace

**Status:** In progress

### Evidence recorded

- [x] Rust workspace created with the `engine` library and `game` binary crates.
- [x] `cargo check --workspace` succeeded during environment setup (reported by the developer).
- [x] Rust stable toolchain version `1.100.1` and target `x86_64-pc-windows-gnu` reported.
- [x] UCRT64 GCC path found.
- [x] GCC target triple reported as `x86_64-w64-mingw32`.
- [x] UCRT64 G++ path found; version `16.2.0` reported.
- [x] CMake `4.5.1` and Git `2.56.1.windows.1` reported.
- [x] Vulkan SDK/loader summary completed; NVIDIA MX130 and Intel UHD 620 enumerated.
- [x] Minimal Win32 C probe compiled with GCC and linked against `user32`.
- [x] Git repository initialized and commits exist on `main`.

### Remaining

- [ ] Verify the Cargo `cc` build script uses the intended UCRT64 compiler when the native build script is introduced.
- [ ] Verify device-level swapchain support and Win32 surface presentation.
- [ ] Confirm runtime behavior of the minimal Win32 probe if not already visually confirmed.

### Exit decision

M0 remains in progress until the remaining environment and hardware checks are completed or explicitly deferred with a recorded reason.

## M1 and later

No implementation evidence is recorded for M1 or later milestones. Use [Roadmap](../ROADMAP.md) for acceptance criteria. Do not mark future milestones complete until tested.
