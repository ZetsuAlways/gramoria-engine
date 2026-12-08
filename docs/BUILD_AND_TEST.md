# Build and Test Guide

**Status:** Initial environment record  
**Last recorded:** 2026-12-08  
**Initial target:** Windows x64 / GNU-UCRT64

This guide separates environment facts reported during setup from commands recommended for future verification. A command is not considered passed until it has actually been run.

## 1. Observed development environment

| Component | Observed state |
|---|---|
| Rust toolchain | `stable-x86_64-pc-windows-gnu` |
| Rust version | `1.100.1` |
| Rust target | `x86_64-pc-windows-gnu` |
| GCC | `D:\Tools\msys64\ucrt64\bin\gcc.exe` |
| G++ | `D:\Tools\msys64\ucrt64\bin\g++.exe`, version `16.2.0` |
| GCC target triple | `x86_64-w64-mingw32` |
| CMake | `4.5.1` |
| Git | `2.56.1.windows.1` |
| Vulkan SDK / loader instance version | `1.4.363` (reported from setup summary) |
| Rust workspace check | `cargo check --workspace` reported successful during setup |
| Minimal Win32 C probe | Compiled and linked with `-luser32` |

The active GNU Rust target and reported GCC target are both x64 GNU/Windows. Compiler paths and versions are environment observations, not a guarantee that Cargo build scripts automatically select the intended compiler.

## 2. Verify tools in PowerShell

Run from a PowerShell session configured to find the MSYS2 UCRT64 tools:

```powershell
rustc --version
rustup show
cargo --version

where.exe gcc
gcc --version
gcc -dumpmachine

where.exe g++
g++ --version

cmake --version
git --version

where.exe vulkaninfo
vulkaninfo --summary
```

Expected GCC target triple:

```text
x86_64-w64-mingw32
```

Check resolved executable paths. Do not assume a command uses the intended compiler merely because it is available on `PATH`.

## 3. Rust workspace checks

From the repository root:

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The initial `cargo check --workspace` was reported successful during bootstrap. The remaining commands are recommended checks and must not be marked as passed until executed against the current checkout.

### 3.1 Win32 platform smoke test

Run the native window example on the Windows x64 development target:

```powershell
cargo run -p engine-platform --example window_smoke
```

With the window open, verify and observe the printed events for:

1. Resize the window several times; `Resized` should report client-area dimensions.
2. Minimize and restore the window; zero-sized dimensions may occur while minimized, followed by the restored client size.
3. Switch away with Alt+Tab and return; expect `FocusChanged { focused: false }` and then `true`.
4. Press and release several keys; expect `KeyDown` and `KeyUp`, with repeat indicated on repeated key-down events.
5. Move the mouse, click buttons, and use the vertical/horizontal wheel; expect the corresponding mouse events.
6. Close the window; expect `CloseRequested`, followed by the example's successful destruction messages.

This is a manual integration smoke test, not an automated proof of every input edge case. Record the exact environment, observed events, and any missing behavior in the milestone log. It does not validate Vulkan surface creation or presentation.

## 4. Native C compilation

The `engine-platform-sys` crate currently compiles `native/platform/win32/platform_win32.c` through `crates/engine-platform-sys/build.rs` using the `cc` crate. The build script rejects targets other than Windows x86_64 and links `user32`.

To verify compiler selection after a clean rebuild, run:

```powershell
cargo clean -p engine-platform-sys
cargo check -p engine-platform-sys -vv
```

Inspect the verbose output and confirm that Cargo invokes the intended MSYS2 UCRT64 GCC for `x86_64-pc-windows-gnu`. Record the exact compiler path and result. The standalone C probe below validates basic compiler/linker availability only; it does not replace this crate-level check.

A standalone Win32 compiler probe may use:

```powershell
gcc .\native_probe.c -o .\native_probe.exe -luser32
```

This probe validates basic compiler/linker availability only. It does not validate the engine's FFI contract, runtime window lifecycle, Vulkan surface creation, or presentation.

## 5. C++ tools

Standalone C++ tools will use CMake and UCRT64 G++. Add a CMake project when the first tool (`assetc`) is actually introduced. Keep these tools separate from the Rust runtime.

## 6. Vulkan diagnostics

Run:

```powershell
vulkaninfo --summary
```

Record:

- Loader/instance version.
- Physical-device names.
- Physical-device API versions and driver versions.
- Relevant instance and device extensions.
- Validation-layer availability.
- Loader and driver warnings.

The summary does not prove that a device supports `VK_KHR_swapchain`, that a queue can present to the engine's actual Win32 surface, or that swapchain creation and frame presentation succeed. Those require an engine prototype.

### 6.1 Engine Vulkan loader diagnostics

Run from the repository root on Windows x64:

```powershell
cargo run -p engine --example vulkan_diagnostics
```

The example prints the loader API version, Vulkan 1.1 baseline availability, the Win32 surface extension pair, debug-utils availability, validation-layer availability, and the complete global instance extension/layer lists.

Record the exact output. A missing loader should produce an actionable Rust error. A missing optional validation layer or debug-utils extension should be reported as unavailable, not treated as a crash. This example does not create a Vulkan instance or prove physical-device/surface presentation support.

### 6.2 Engine Vulkan instance diagnostics

Run from the repository root on Windows x64:

```powershell
cargo run -p engine --example vulkan_instance_diagnostics
```

This example creates and then explicitly drops a Vulkan 1.1 instance. It reports whether the Khronos validation layer and debug-utils messenger were enabled. Required Win32 surface extensions are mandatory for this initial backend; missing support or an instance-creation failure is returned as an actionable error.

The debug messenger is created after the instance and therefore does not capture messages emitted during `vkCreateInstance`. This example does not create a Win32 surface or select a physical device.

The pure capability tests can run without a Vulkan loader:

```powershell
cargo test -p engine
```


### 6.3 Win32 Vulkan surface diagnostics

Run on Windows x64:

```powershell
cargo run -p engine --example vulkan_surface_diagnostics
```

Expected successful output includes surface creation, surface destruction, and Vulkan instance/loader teardown messages. Run with the Khronos validation layer available and record any validation messages. Confirm the window is created and remains valid while the surface exists.

This verifies only instance-to-window surface creation and teardown. It does not enumerate physical devices, query queue-family presentation support, create a logical device, or present a frame.

### 6.4 Physical-device and surface capability inventory

Run on Windows x64:

```powershell
cargo run -p engine --example vulkan_device_inventory
```

This creates a temporary Win32 window and Vulkan surface, then inventories every physical device returned by the Vulkan instance. For each device it reports:

- Device name, type, vendor/device IDs, physical-device API version, and raw driver-version value.
- Device extensions and `VK_KHR_swapchain` availability.
- The complete Vulkan 1.0 core feature structure, plus a concise subset for quick inspection.
- Vulkan 1.1 core features, queried through the Vulkan 1.1 feature chain only when the physical device reports API 1.1 or newer.
- Queue-family count, queue flags, timestamp bits, transfer granularity, and per-family surface-present support.
- Surface image-count and extent limits, transforms, usage flags, composite-alpha support, formats, and present modes.

The raw driver-version value is intentionally not decoded because its encoding is vendor-specific. Queue-family present support is queried against the exact surface created by this example.

This inventory section does not create a logical device, enable any queried feature, create a swapchain, or present a frame. The example then prints the M3.3 selection report described in section 6.5. Record the complete output, especially whether each physical device supports `VK_KHR_swapchain`, a graphics queue, a present queue, and nonempty surface format/present-mode lists.

### 6.5 Physical-device selection policy

The `vulkan_device_inventory` example also prints the M3.3 selection report: eligibility, selected state, graphics/present queue-family indices, and rejection reasons for every adapter.

Run automatic selection:

```powershell
cargo run -p engine --example vulkan_device_inventory
```

For an explicit zero-based physical-device inventory index (useful for adapter debugging), pass the index after Cargo's `--` separator:

```powershell
cargo run -p engine --example vulkan_device_inventory -- 0
```

Explicit selection never falls back to another adapter. If the requested index is missing or fails any mandatory requirement, the report says that no device was selected. The index is only meaningful for the current enumeration run.

The policy requires Vulkan 1.1+, `VK_KHR_swapchain`, nonzero graphics and present queues, and nonempty surface format and present-mode lists. It prefers one queue family for graphics and presentation but accepts separate families. This remains a selection report only; it does not create a logical device or present a frame.

## 7. Evidence policy

For every test, record:

- Exact command or manual procedure.
- Date and environment.
- Pass/fail result.
- Relevant output or log location.
- Known limitations.

Never mark a test as passed based only on planned code, an installed SDK, or expected behavior.

