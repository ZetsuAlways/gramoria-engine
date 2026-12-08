//! Physical-device capability inventory for a concrete Vulkan surface.

use std::ffi::CStr;
use std::marker::PhantomData;

use ash::vk;

use super::{ApiVersion, VulkanError, VulkanInstance, VulkanSurface};

/// Snapshot of Vulkan 1.0 core features relevant to the initial renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceFeatureSummary {
    pub robust_buffer_access: bool,
    pub geometry_shader: bool,
    pub tessellation_shader: bool,
    pub fill_mode_non_solid: bool,
    pub wide_lines: bool,
    pub sampler_anisotropy: bool,
    pub texture_compression_bc: bool,
    pub multi_draw_indirect: bool,
    pub shader_int64: bool,
}

impl From<vk::PhysicalDeviceFeatures> for DeviceFeatureSummary {
    fn from(features: vk::PhysicalDeviceFeatures) -> Self {
        Self {
            robust_buffer_access: features.robust_buffer_access == vk::TRUE,
            geometry_shader: features.geometry_shader == vk::TRUE,
            tessellation_shader: features.tessellation_shader == vk::TRUE,
            fill_mode_non_solid: features.fill_mode_non_solid == vk::TRUE,
            wide_lines: features.wide_lines == vk::TRUE,
            sampler_anisotropy: features.sampler_anisotropy == vk::TRUE,
            texture_compression_bc: features.texture_compression_bc == vk::TRUE,
            multi_draw_indirect: features.multi_draw_indirect == vk::TRUE,
            shader_int64: features.shader_int64 == vk::TRUE,
        }
    }
}

/// Vulkan 1.1 core feature support, queried only when the physical device
/// advertises Vulkan 1.1 or newer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vulkan11FeatureSummary {
    pub storage_buffer16_bit_access: bool,
    pub uniform_and_storage_buffer16_bit_access: bool,
    pub storage_push_constant16: bool,
    pub storage_input_output16: bool,
    pub multiview: bool,
    pub multiview_geometry_shader: bool,
    pub multiview_tessellation_shader: bool,
    pub variable_pointers_storage_buffer: bool,
    pub variable_pointers: bool,
    pub protected_memory: bool,
    pub sampler_ycbcr_conversion: bool,
    pub shader_draw_parameters: bool,
}

impl From<vk::PhysicalDeviceVulkan11Features<'_>> for Vulkan11FeatureSummary {
    fn from(features: vk::PhysicalDeviceVulkan11Features<'_>) -> Self {
        Self {
            storage_buffer16_bit_access: features.storage_buffer16_bit_access == vk::TRUE,
            uniform_and_storage_buffer16_bit_access: features.uniform_and_storage_buffer16_bit_access == vk::TRUE,
            storage_push_constant16: features.storage_push_constant16 == vk::TRUE,
            storage_input_output16: features.storage_input_output16 == vk::TRUE,
            multiview: features.multiview == vk::TRUE,
            multiview_geometry_shader: features.multiview_geometry_shader == vk::TRUE,
            multiview_tessellation_shader: features.multiview_tessellation_shader == vk::TRUE,
            variable_pointers_storage_buffer: features.variable_pointers_storage_buffer == vk::TRUE,
            variable_pointers: features.variable_pointers == vk::TRUE,
            protected_memory: features.protected_memory == vk::TRUE,
            sampler_ycbcr_conversion: features.sampler_ycbcr_conversion == vk::TRUE,
            shader_draw_parameters: features.shader_draw_parameters == vk::TRUE,
        }
    }
}

/// Queue-family capabilities and support for presenting to this Win32 surface.
#[derive(Clone, Debug)]
pub struct QueueFamilyInfo {
    pub index: u32,
    pub queue_count: u32,
    pub flags: vk::QueueFlags,
    pub timestamp_valid_bits: u32,
    pub min_image_transfer_granularity: vk::Extent3D,
    pub supports_present: bool,
}

/// Capability snapshot for one enumerated physical device.
///
/// The raw handle is non-owning and is valid only while the originating
/// Vulkan instance remains alive. The inventory borrows that instance.
#[derive(Debug)]
pub struct PhysicalDeviceInfo<'instance> {
    raw: vk::PhysicalDevice,
    _instance: PhantomData<&'instance ash::Instance>,
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub device_type: &'static str,
    pub api_version: ApiVersion,
    /// Raw driver version. Its bit layout is vendor-specific.
    pub driver_version_raw: u32,
    pub extensions: Vec<String>,
    pub supports_swapchain: bool,
    pub features: DeviceFeatureSummary,
    /// Complete Vulkan 1.0 core feature snapshot returned by the driver.
    pub core_features: vk::PhysicalDeviceFeatures,
    /// Present only when the physical device reports Vulkan 1.1 or newer.
    pub vulkan_11_features: Option<Vulkan11FeatureSummary>,
    pub queue_families: Vec<QueueFamilyInfo>,
    pub surface_capabilities: vk::SurfaceCapabilitiesKHR,
    pub surface_formats: Vec<vk::SurfaceFormatKHR>,
    pub present_modes: Vec<vk::PresentModeKHR>,
}

impl PhysicalDeviceInfo<'_> {
    /// Borrows the non-owning Vulkan physical-device handle.
    pub fn raw(&self) -> vk::PhysicalDevice {
        self.raw
    }

    pub fn has_graphics_queue(&self) -> bool {
        self.queue_families
            .iter()
            .any(|queue| queue.queue_count > 0 && queue.flags.contains(vk::QueueFlags::GRAPHICS))
    }

    pub fn has_present_queue(&self) -> bool {
        self.queue_families
            .iter()
            .any(|queue| queue.queue_count > 0 && queue.supports_present)
    }

    pub fn has_graphics_and_present_queue(&self) -> bool {
        self.queue_families.iter().any(|queue| {
            queue.queue_count > 0
                && queue.flags.contains(vk::QueueFlags::GRAPHICS)
                && queue.supports_present
        })
    }

    pub fn has_usable_surface_support(&self) -> bool {
        !self.surface_formats.is_empty() && !self.present_modes.is_empty()
    }
}

/// Inventory of physical devices queried against a specific live surface.
///
/// This is diagnostic data only: it does not create a logical device,
/// enable features, or choose an adapter.
#[derive(Debug)]
pub struct VulkanDeviceInventory<'instance> {
    _instance: PhantomData<&'instance ash::Instance>,
    devices: Vec<PhysicalDeviceInfo<'instance>>,
}

impl<'instance> VulkanDeviceInventory<'instance> {
    /// Enumerates devices and queries their support for the supplied surface.
    pub fn query(surface: &VulkanSurface<'instance, '_, '_>) -> Result<Self, VulkanError> {
        // Obtain the owner from the surface itself so a caller cannot pair a
        // surface with a different Vulkan instance.
        let instance = surface.instance();
        let raw_instance = instance.raw();
        let surface_loader = ash::khr::surface::Instance::new(instance.entry(), raw_instance);

        // SAFETY: the instance is live and owns the dispatch used for enumeration.
        let physical_devices = unsafe { raw_instance.enumerate_physical_devices() }.map_err(
            |result| VulkanError::VulkanCall {
                operation: "vkEnumeratePhysicalDevices",
                result,
            },
        )?;

        let mut devices = Vec::with_capacity(physical_devices.len());

        for physical_device in physical_devices {
            // SAFETY: physical_device was returned by this live Vulkan instance.
            let properties = unsafe {
                raw_instance.get_physical_device_properties(physical_device)
            };

            // SAFETY: physical_device belongs to this instance.
            let extension_properties = unsafe {
                raw_instance.enumerate_device_extension_properties(physical_device)
            }
            .map_err(|result| VulkanError::VulkanCall {
                operation: "vkEnumerateDeviceExtensionProperties",
                result,
            })?;

            let extensions: Vec<String> = extension_properties
                .iter()
                .map(|property| {
                    // SAFETY: Vulkan extension names are fixed-size null-terminated arrays.
                    unsafe { CStr::from_ptr(property.extension_name.as_ptr()) }
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();

            let device_api_version = ApiVersion::from_raw(properties.api_version);
            let (raw_features, vulkan_11_features) = if device_api_version.supports_vulkan_1_1() {
                let mut features_11 = vk::PhysicalDeviceVulkan11Features::default();
                let mut features_2 = vk::PhysicalDeviceFeatures2::default()
                    .push_next(&mut features_11);

                // SAFETY: the Vulkan instance requested API 1.1, the device reports
                // API 1.1+, and both feature structures are valid for this query chain.
                unsafe {
                    raw_instance.get_physical_device_features2(physical_device, &mut features_2)
                };

                (
                    features_2.features,
                    Some(Vulkan11FeatureSummary::from(features_11)),
                )
            } else {
                // SAFETY: the Vulkan 1.0 feature query is valid for every enumerated device.
                (
                    unsafe { raw_instance.get_physical_device_features(physical_device) },
                    None,
                )
            };

            // SAFETY: physical_device belongs to this instance; queue-family
            // properties are returned by value by Vulkan and require no cleanup.
            let queue_properties = unsafe {
                raw_instance.get_physical_device_queue_family_properties(physical_device)
            };

            let mut queue_families = Vec::with_capacity(queue_properties.len());
            for (index, queue) in queue_properties.iter().enumerate() {
                // SAFETY: queue index comes from this physical device's queue-family list;
                // surface belongs to the same live instance.
                let supports_present = unsafe {
                    surface_loader.get_physical_device_surface_support(
                        physical_device,
                        index as u32,
                        surface.raw(),
                    )
                }
                .map_err(|result| VulkanError::VulkanCall {
                    operation: "vkGetPhysicalDeviceSurfaceSupportKHR",
                    result,
                })?;

                queue_families.push(QueueFamilyInfo {
                    index: index as u32,
                    queue_count: queue.queue_count,
                    flags: queue.queue_flags,
                    timestamp_valid_bits: queue.timestamp_valid_bits,
                    min_image_transfer_granularity: queue.min_image_transfer_granularity,
                    supports_present,
                });
            }

            // SAFETY: physical_device and surface are valid and belong to this instance.
            let surface_capabilities = unsafe {
                surface_loader.get_physical_device_surface_capabilities(
                    physical_device,
                    surface.raw(),
                )
            }
            .map_err(|result| VulkanError::VulkanCall {
                operation: "vkGetPhysicalDeviceSurfaceCapabilitiesKHR",
                result,
            })?;

            // SAFETY: physical_device and surface are valid and belong to this instance.
            let surface_formats = unsafe {
                surface_loader.get_physical_device_surface_formats(
                    physical_device,
                    surface.raw(),
                )
            }
            .map_err(|result| VulkanError::VulkanCall {
                operation: "vkGetPhysicalDeviceSurfaceFormatsKHR",
                result,
            })?;

            // SAFETY: physical_device and surface are valid and belong to this instance.
            let present_modes = unsafe {
                surface_loader.get_physical_device_surface_present_modes(
                    physical_device,
                    surface.raw(),
                )
            }
            .map_err(|result| VulkanError::VulkanCall {
                operation: "vkGetPhysicalDeviceSurfacePresentModesKHR",
                result,
            })?;

            let device_name = {
                // SAFETY: Vulkan guarantees device_name is null-terminated.
                unsafe { CStr::from_ptr(properties.device_name.as_ptr()) }
                    .to_string_lossy()
                    .into_owned()
            };

            devices.push(PhysicalDeviceInfo {
                raw: physical_device,
                _instance: PhantomData,
                name: device_name,
                vendor_id: properties.vendor_id,
                device_id: properties.device_id,
                device_type: device_type_name(properties.device_type),
                api_version: device_api_version,
                driver_version_raw: properties.driver_version,
                supports_swapchain: extensions
                    .iter()
                    .any(|extension| extension.as_bytes() == ash::khr::swapchain::NAME.to_bytes()),
                extensions,
                features: DeviceFeatureSummary::from(raw_features),
                core_features: raw_features,
                vulkan_11_features,
                queue_families,
                surface_capabilities,
                surface_formats,
                present_modes,
            });
        }

        Ok(Self {
            _instance: PhantomData,
            devices,
        })
    }

    pub fn devices(&self) -> &[PhysicalDeviceInfo<'instance>] {
        &self.devices
    }

    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }
}

fn device_type_name(device_type: vk::PhysicalDeviceType) -> &'static str {
    match device_type {
        vk::PhysicalDeviceType::OTHER => "Other",
        vk::PhysicalDeviceType::INTEGRATED_GPU => "Integrated GPU",
        vk::PhysicalDeviceType::DISCRETE_GPU => "Discrete GPU",
        vk::PhysicalDeviceType::VIRTUAL_GPU => "Virtual GPU",
        vk::PhysicalDeviceType::CPU => "CPU",
        _ => "Unknown",
    }
}
