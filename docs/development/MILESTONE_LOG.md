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

## M1 — Native Win32 platform

**Status:** In progress; ABI foundation staged on `work/m1.1-platform-ffi-foundation`. No Windows-target build or runtime window test has been recorded yet.

### M1.1 — FFI and native build foundation

- ABI v1 declarations added to `crates/engine-platform-sys/src/lib.rs`.
- Matching C declarations and compile-time structure-size assertions added under `native/platform/win32/`.
- The low-level sys crate is registered in the Cargo workspace and uses the `cc` build dependency.
- Rust tests for ABI version and shared-structure layout are present but have not yet been run on the target toolchain.
- [ ] Run `cargo check -p engine-platform-sys -vv` on Windows x64 and verify UCRT64 GCC selection.
- [ ] Run `cargo test -p engine-platform-sys` on Windows x64.
- [ ] Regenerate and commit `Cargo.lock` after Cargo resolves the new build dependency.

### Remaining M1 work

- [ ] Implement Win32 window creation and destruction.
- [ ] Implement the message pump and event translation.
- [ ] Implement and test the safe Rust `engine-platform` wrapper.
- [ ] Verify event delivery, thread affinity, resize/minimize/restore, and shutdown behavior.

M1 is not accepted until its full roadmap acceptance criteria have been verified on Windows.

## M2 and later

No implementation or test evidence is recorded for M2 or later milestones. Use [Roadmap](../ROADMAP.md) for their acceptance criteria. Do not mark future milestones complete until tested.
