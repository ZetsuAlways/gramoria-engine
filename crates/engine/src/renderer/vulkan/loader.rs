use std::ffi::{CStr, c_char};
use std::fmt;

use ash::{Entry, vk};
use engine_platform::PlatformError;

const WIN32_SURFACE_EXTENSION: &str = "VK_KHR_win32_surface";
const SURFACE_EXTENSION: &str = "VK_KHR_surface";
const DEBUG_UTILS_EXTENSION: &str = "VK_EXT_debug_utils";
const VALIDATION_LAYER: &str = "VK_LAYER_KHRONOS_validation";

/// Vulkan API version reported by the installed loader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApiVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl ApiVersion {
    pub(crate) fn from_raw(raw: u32) -> Self {
        Self {
            major: vk::api_version_major(raw),
            minor: vk::api_version_minor(raw),
            patch: vk::api_version_patch(raw),
        }
    }

    /// Returns whether this version meets the project's Vulkan 1.1 baseline.
    pub fn supports_vulkan_1_1(self) -> bool {
        (self.major, self.minor) >= (1, 1)
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Errors encountered while loading Vulkan or querying loader capabilities.
#[derive(Debug)]
pub enum VulkanError {
    LoaderUnavailable(String),
    UnsupportedApiVersion {
        required: ApiVersion,
        available: ApiVersion,
    },
    MissingRequiredExtension(&'static str),
    Platform(PlatformError),
    VulkanCall {
        operation: &'static str,
        result: vk::Result,
    },
}

impl fmt::Display for VulkanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LoaderUnavailable(message) => {
                write!(formatter, "Vulkan loader could not be loaded: {message}")
            }
            Self::UnsupportedApiVersion {
                required,
                available,
            } => write!(
                formatter,
                "Vulkan loader API {available} is below the required baseline {required}"
            ),
            Self::MissingRequiredExtension(name) => {
                write!(
                    formatter,
                    "Required Vulkan instance extension is unavailable: {name}"
                )
            }
            Self::Platform(error) => write!(formatter, "Platform window error: {error}"),
            Self::VulkanCall { operation, result } => {
                write!(formatter, "{operation} failed: {result:?}")
            }
        }
    }
}

impl std::error::Error for VulkanError {}

/// Capabilities advertised globally by the installed Vulkan loader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VulkanCapabilities {
    api_version: ApiVersion,
    instance_extensions: Vec<String>,
    instance_layers: Vec<String>,
}

impl VulkanCapabilities {
    pub fn api_version(&self) -> ApiVersion {
        self.api_version
    }

    pub fn instance_extensions(&self) -> &[String] {
        &self.instance_extensions
    }

    pub fn instance_layers(&self) -> &[String] {
        &self.instance_layers
    }

    pub fn has_instance_extension(&self, name: &str) -> bool {
        self.instance_extensions
            .iter()
            .any(|extension| extension == name)
    }

    pub fn has_instance_layer(&self, name: &str) -> bool {
        self.instance_layers.iter().any(|layer| layer == name)
    }

    /// Checks the two global extensions needed by the initial Win32 surface path.
    pub fn has_win32_surface_extensions(&self) -> bool {
        self.has_instance_extension(SURFACE_EXTENSION)
            && self.has_instance_extension(WIN32_SURFACE_EXTENSION)
    }

    pub fn has_debug_utils(&self) -> bool {
        self.has_instance_extension(DEBUG_UTILS_EXTENSION)
    }

    pub fn has_khronos_validation_layer(&self) -> bool {
        self.has_instance_layer(VALIDATION_LAYER)
    }
}

/// Owns the dynamically loaded Vulkan entry points and their capability snapshot.
///
/// The `Entry` must outlive every Vulkan instance and all dispatch objects
/// created from it. Keep this owner alive for the full renderer lifetime.
pub struct VulkanLoader {
    entry: Entry,
    capabilities: VulkanCapabilities,
}

impl VulkanLoader {
    /// Loads the platform Vulkan loader and enumerates global instance support.
    pub fn load() -> Result<Self, VulkanError> {
        // Safety: ash loads the operating system's Vulkan loader and retains
        // the dynamic-library handle inside Entry for the lifetime of this value.
        let entry = unsafe { Entry::load() }
            .map_err(|error| VulkanError::LoaderUnavailable(error.to_string()))?;

        // Safety: the entry point is provided by the loaded Vulkan loader.
        let raw_api_version = unsafe { entry.try_enumerate_instance_version() }
            .map_err(|result| VulkanError::VulkanCall {
                operation: "vkEnumerateInstanceVersion",
                result,
            })?
            .unwrap_or_else(|| vk::make_api_version(0, 1, 0, 0));

        // Safety: both enumeration calls use entry points from the live Entry.
        let extension_properties = unsafe { entry.enumerate_instance_extension_properties(None) }
            .map_err(|result| VulkanError::VulkanCall {
            operation: "vkEnumerateInstanceExtensionProperties",
            result,
        })?;

        // Safety: layer enumeration uses the live Vulkan entry point.
        let layer_properties =
            unsafe { entry.enumerate_instance_layer_properties() }.map_err(|result| {
                VulkanError::VulkanCall {
                    operation: "vkEnumerateInstanceLayerProperties",
                    result,
                }
            })?;

        let instance_extensions = extension_properties
            .iter()
            .map(|property| vk_name_to_string(&property.extension_name))
            .collect();

        let instance_layers = layer_properties
            .iter()
            .map(|property| vk_name_to_string(&property.layer_name))
            .collect();

        let capabilities = VulkanCapabilities {
            api_version: ApiVersion::from_raw(raw_api_version),
            instance_extensions,
            instance_layers,
        };

        Ok(Self {
            entry,
            capabilities,
        })
    }

    pub fn capabilities(&self) -> &VulkanCapabilities {
        &self.capabilities
    }

    /// Exposes the raw ash entry for the next Vulkan initialization layer.
    ///
    /// The returned reference is borrowed from this loader; do not outlive it.
    pub fn entry(&self) -> &Entry {
        &self.entry
    }
}

fn vk_name_to_string(name: &[c_char]) -> String {
    // Safety: Vulkan specifies fixed-size extension/layer name arrays as
    // null-terminated strings in the corresponding property structures.
    unsafe { CStr::from_ptr(name.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capabilities() -> VulkanCapabilities {
        VulkanCapabilities {
            api_version: ApiVersion {
                major: 1,
                minor: 3,
                patch: 0,
            },
            instance_extensions: vec![
                SURFACE_EXTENSION.to_owned(),
                WIN32_SURFACE_EXTENSION.to_owned(),
                DEBUG_UTILS_EXTENSION.to_owned(),
            ],
            instance_layers: vec![VALIDATION_LAYER.to_owned()],
        }
    }

    #[test]
    fn api_version_checks_vulkan_1_1_baseline() {
        assert!(
            !ApiVersion {
                major: 1,
                minor: 0,
                patch: 99,
            }
            .supports_vulkan_1_1()
        );

        assert!(
            ApiVersion {
                major: 1,
                minor: 1,
                patch: 0,
            }
            .supports_vulkan_1_1()
        );

        assert!(
            ApiVersion {
                major: 1,
                minor: 3,
                patch: 0,
            }
            .supports_vulkan_1_1()
        );
    }

    #[test]
    fn capabilities_report_required_optional_support() {
        let capabilities = capabilities();

        assert!(capabilities.has_win32_surface_extensions());
        assert!(capabilities.has_debug_utils());
        assert!(capabilities.has_khronos_validation_layer());
        assert!(capabilities.has_instance_extension(SURFACE_EXTENSION));
        assert!(!capabilities.has_instance_extension("VK_EXT_not_real"));
    }

    #[test]
    fn missing_win32_extension_is_reported() {
        let mut capabilities = capabilities();
        capabilities
            .instance_extensions
            .retain(|extension| extension != WIN32_SURFACE_EXTENSION);

        assert!(!capabilities.has_win32_surface_extensions());
    }
}
