# GPU Compatibility Record

**Status:** Initial inventory; presentation not yet verified\
**Date:** 2026-12-07

## 1. Observed inventory

Based on the developer-reported `vulkaninfo --summary` output:

```txt
  -----------------------------------------------------------------------
  Item                                Observation
  ----------------------------------- -----------------------------------
  Vulkan SDK/loader instance version  `1.4.363`

  `VK_KHR_surface`                    Listed at instance level

  `VK_KHR_win32_surface`              Listed at instance level

  `VK_EXT_debug_utils`                Listed at instance level

  `VK_LAYER_KHRONOS_validation`       Available

  NVIDIA GeForce MX130                Physical device, API `1.4.312`,
                                      driver `582.78.0.0`

  Intel UHD Graphics 620              Physical device, API `1.0.50`
  -----------------------------------------------------------------------
```

A loader warning referencing the Intel driver was observed. Both
physical devices were nevertheless enumerated. The warning is diagnostic
information, not proof that Vulkan initialization failed.

## 2. Current assessment

-   NVIDIA MX130 is the preferred development candidate because its
    reported device API version exceeds the proposed Vulkan 1.1
    baseline.
-   Intel UHD Graphics 620 reports API `1.0.50`, below the proposed
    Vulkan 1.1 baseline.
-   This is an inventory assessment only. Neither device has yet been
    verified for presentation to the engine's actual Win32 surface.

## 3. Not yet verified

-   Device-level `VK_KHR_swapchain`.
-   Graphics queue availability.
-   Presentation support for the actual Win32 surface.
-   Surface capabilities and formats.
-   Present modes.
-   Logical device creation with required queues/extensions.
-   Swapchain creation.
-   Successful deterministic frame presentation.

## 4. Compatibility gate

A device is considered usable by the initial renderer only when all
required checks pass: 1. Device API version meets the selected baseline.
2. Required device extensions and features are supported. 3. A graphics
queue is available. 4. A queue can present to the created Win32 surface.
5. Surface formats and present modes are usable. 6. Swapchain creation
succeeds. 7. A deterministic frame is presented. 8. The milestone test
path has no unresolved Vulkan validation errors.

Do not infer GPU support from the Vulkan SDK version installed on the
development machine.
