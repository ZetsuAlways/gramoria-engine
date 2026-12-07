# Build and Test Guide

**Status:** Initial environment record\
**Date:** 2026-12-07\
**Initial target:** Windows x64 / GNU-UCRT64

## 1. Current observed environment

```txt
  Component                              Observed state
  -------------------------------------- --------------------------------------------------------
  Rust toolchain                         `stable-x86_64-pc-windows-gnu`
  Rust version                           `1.100.1`
  Rust target                            `x86_64-pc-windows-gnu`
  GCC                                    `D:\Tools\msys64\ucrt64\bin\gcc.exe`
  G++                                    `D:\Tools\msys64\ucrt64\bin\g++.exe`, version `16.2.0`
  GCC target triple                      `x86_64-w64-mingw32`
  CMake                                  `4.5.1`
  Git                                    `2.56.1.windows.1`
  Vulkan SDK / loader instance version   `1.4.363`
  Rust workspace check                   Passed
  Minimal Win32 C compile probe          Compiled successfully
```

The active GNU Rust target and the reported GCC target are both x64
GNU/Windows. The native C probe was compiled with `-luser32`. Runtime
behavior of the popup should be manually confirmed if it was not visibly
observed.

## 2. Verify tools in PowerShell

``` powershell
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

Expected target triple from GCC:

``` text
x86_64-w64-mingw32
```

Do not assume a command resolves to the intended compiler merely because
it exists. Check the resolved path.

## 3. Rust workspace

From the repository root:

``` powershell
cargo check --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

At bootstrap, `cargo check --workspace` has been reported successful.
The other commands are recommended checks and must not be marked passed
until executed.

## 4. Native C compilation

Cargo should compile native platform C through a build script using the
`cc` crate. Verify the build output selects the intended UCRT64 GCC. Do
not manually assume the compiler selected by Cargo.

For a standalone Win32 compiler probe, a minimal source can include
`windows.h` and call a basic Win32 API. Compile and link with the
appropriate Windows system library, for example:

``` powershell
gcc .\native_probe.c -o .\native_probe.exe -luser32
```

This probe validates basic compiler/linker availability only. It does
not validate the engine's FFI, Vulkan surface creation, or presentation.

## 5. C++ tools

Standalone C++ tools will use CMake and UCRT64 G++. Keep them separate
from the Rust runtime. Add a CMake project when the first tool
(`assetc`) is actually introduced.

## 6. Vulkan diagnostics

Run:

``` powershell
vulkaninfo --summary
```

Record: - Loader/instance version. - Physical device names. -
Physical-device API versions and driver versions. - Relevant
instance/device extensions and validation-layer availability. - Any
loader/driver warnings.

The summary command does not prove that a device supports
`VK_KHR_swapchain`, that a queue can present to the created Win32
surface, or that swapchain creation/presentation succeeds. Those require
an engine prototype.

## 7. Evidence policy

For every test, record: - Exact command or manual procedure. - Date and
environment. - Pass/fail result. - Relevant output or log location. -
Known limitations.

Never mark a test as passed based only on planned code or expected
behavior.
