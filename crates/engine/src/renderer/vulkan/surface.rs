//! Win32 Vulkan surface ownership.

use ash::vk;
use engine_platform::Window;

use super::{VulkanError, VulkanInstance};

/// Owns a Win32 Vulkan surface.
///
/// Both parent objects are borrowed for this value's lifetime:
/// - the Vulkan instance must outlive its surface;
/// - the native window must outlive its surface.
///
/// This also prevents the window from being mutably destroyed while the
/// surface is alive. The surface is destroyed before either borrow ends.
pub struct VulkanSurface<'instance, 'window, 'loader> {
    _instance: &'instance VulkanInstance<'loader>,
    _window: &'window Window,
    surface: vk::SurfaceKHR,
    surface_loader: ash::khr::surface::Instance,
}

impl<'instance, 'window, 'loader> VulkanSurface<'instance, 'window, 'loader> {
    /// Creates a Vulkan surface from the window's borrowed HWND and HINSTANCE.
    pub fn create(
        instance: &'instance VulkanInstance<'loader>,
        window: &'window Window,
    ) -> Result<Self, VulkanError> {
        let handles = window.native_handles().map_err(VulkanError::Platform)?;

        let create_info = vk::Win32SurfaceCreateInfoKHR::default()
            .hinstance(handles.hinstance() as vk::HINSTANCE)
            .hwnd(handles.hwnd() as vk::HWND);

        let win32_surface_loader =
            ash::khr::win32_surface::Instance::new(instance.entry(), instance.raw());

        // SAFETY: the instance enabled VK_KHR_win32_surface; both native
        // handles are borrowed from a live Window and remain valid for the
        // duration of this call and the returned surface's lifetime.
        let surface = unsafe {
            win32_surface_loader.create_win32_surface(&create_info, None)
        }
        .map_err(|result| VulkanError::VulkanCall {
            operation: "vkCreateWin32SurfaceKHR",
            result,
        })?;

        let surface_loader = ash::khr::surface::Instance::new(instance.entry(), instance.raw());

        Ok(Self {
            _instance: instance,
            _window: window,
            surface,
            surface_loader,
        })
    }

    /// Borrows the raw surface handle for capability and presentation queries.
    pub fn raw(&self) -> vk::SurfaceKHR {
        self.surface
    }

    /// Returns the exact Vulkan instance that owns this surface.
    pub(crate) fn instance(&self) -> &'instance VulkanInstance<'loader> {
        self._instance
    }
}

impl Drop for VulkanSurface<'_, '_, '_> {
    fn drop(&mut self) {
        // SAFETY: this surface belongs to the borrowed live instance and is
        // destroyed before the instance and native window can be dropped.
        unsafe { self.surface_loader.destroy_surface(self.surface, None) };
    }
}
