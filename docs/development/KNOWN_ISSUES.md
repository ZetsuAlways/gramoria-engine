# Known Issues and Unverified Items

**Last reviewed:** 2026-12-07

## Open / unverified

```txt
  -------------------------------------------------------------------------------
  ID                Item                 Impact                 Next action
  ----------------- -------------------- ---------------------- -----------------
  KI-001            Initial Git commit   Repository baseline    Check
                    status has not been  may not be recoverable `git status` and
                    evidenced in the     as a clean checkpoint. `git log`; create
                    current project                             the initial
                    record.                                     commit if
                                                                appropriate.

  KI-002            Cargo `cc`           Native C build could   Add the build
                    build-script         select an unintended   dependency when
                    compiler selection   compiler.              M1 starts and
                    has not yet been                            inspect verbose
                    verified.                                   build output.

  KI-003            Device-level         Cannot yet create a    Query device
                    `VK_KHR_swapchain`   presentation-capable   extensions
                    support is           logical device.        through the
                    unverified.                                 Vulkan prototype.

  KI-004            Win32 surface        Renderer may not be    Create a Win32
                    presentation support able to present on a   surface and query
                    is unverified for    selected adapter.      queue-family
                    both adapters.                              presentation
                                                                support.

  KI-005            Swapchain creation   M4 acceptance gate is  Complete M3 then
                    and clear-frame      not met.               M4.
                    presentation are                            
                    unverified.                                 

  KI-006            Runtime display of   Compile/link success   Run the probe
                    the minimal Win32    is known; visible      again and confirm
                    probe was not        runtime behavior may   the window
                    separately confirmed need confirmation.     appears and
                    in the written                              closes normally.
                    record.                                     
  -------------------------------------------------------------------------------
```

## Resolved / observed

-   Rust toolchain file typo was corrected to use the stable channel.
-   `cargo check --workspace` succeeded.
-   UCRT64 GCC and G++ executables were found.
-   G++ version `16.2.0` was reported.
-   Minimal Win32 C probe compilation succeeded.

## Issue policy

Do not remove an issue simply because code was written. Close it only
after the relevant behavior has been tested and evidence is recorded.
