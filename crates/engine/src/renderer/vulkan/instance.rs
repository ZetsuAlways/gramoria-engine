//! Vulkan instance ownership and optional development diagnostics.

use std::ffi::{CStr, c_char};
use std::io::Write;

use ash::vk;

use super::{ApiVersion, VulkanError, VulkanLoader};

const REQUIRED_INSTANCE_EXTENSIONS: [&CStr; 2] = [c"VK_KHR_surface", c"VK_KHR_win32_surface"];

const VALIDATION_LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";
const DEBUG_UTILS_EXTENSION: &CStr = c"VK_EXT_debug_utils";

/// Owns a Vulkan instance and optional debug messenger.
///
/// The stored borrow of `VulkanLoader` guarantees that the dynamically loaded
/// `Entry` remains alive until this instance has been destroyed.
pub struct VulkanInstance<'loader> {
    loader: &'loader VulkanLoader,
    instance: ash::Instance,
    debug_utils: Option<ash::ext::debug_utils::Instance>,
    debug_messenger: Option<vk::DebugUtilsMessengerEXT>,
    validation_enabled: bool,
    debug_utils_enabled: bool,
}

impl<'loader> VulkanInstance<'loader> {
    /// Creates a Vulkan 1.1 instance for the initial Win32 surface backend.
    ///
    /// The two Win32 surface extensions are mandatory. Validation and
    /// debug-utils are enabled independently when advertised by the loader.
    pub fn create(loader: &'loader VulkanLoader) -> Result<Self, VulkanError> {
        let capabilities = loader.capabilities();
        let available_api = capabilities.api_version();
        let required_api = ApiVersion {
            major: 1,
            minor: 1,
            patch: 0,
        };

        if !available_api.supports_vulkan_1_1() {
            return Err(VulkanError::UnsupportedApiVersion {
                required: required_api,
                available: available_api,
            });
        }

        for extension in REQUIRED_INSTANCE_EXTENSIONS {
            let name = extension.to_str().expect("Vulkan extension names are ASCII");
            if !capabilities.has_instance_extension(name) {
                return Err(VulkanError::MissingRequiredExtension(name));
            }
        }

        let validation_enabled = capabilities.has_khronos_validation_layer();
        let debug_utils_enabled = capabilities.has_debug_utils();

        let mut extension_names: Vec<*const c_char> = REQUIRED_INSTANCE_EXTENSIONS
            .iter()
            .map(|extension| extension.as_ptr())
            .collect();
        if debug_utils_enabled {
            extension_names.push(DEBUG_UTILS_EXTENSION.as_ptr());
        }

        let layer_names: Vec<*const c_char> = if validation_enabled {
            vec![VALIDATION_LAYER.as_ptr()]
        } else {
            Vec::new()
        };

        let application_info = vk::ApplicationInfo::default()
            .application_name(c"Gramoria")
            .application_version(vk::make_api_version(0, 0, 1, 0))
            .engine_name(c"Gramoria Engine")
            .engine_version(vk::make_api_version(0, 0, 1, 0))
            .api_version(vk::make_api_version(0, 1, 1, 0));

        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&application_info)
            .enabled_extension_names(&extension_names)
            .enabled_layer_names(&layer_names);

        // SAFETY: the Entry is owned by the borrowed loader; all C strings and
        // pointer arrays remain alive for the duration of vkCreateInstance.
        let instance = unsafe { loader.entry().create_instance(&create_info, None) }
            .map_err(|result| VulkanError::VulkanCall {
                operation: "vkCreateInstance",
                result,
            })?;

        let (debug_utils, debug_messenger) = if debug_utils_enabled {
            let debug_utils = ash::ext::debug_utils::Instance::new(loader.entry(), &instance);
            let debug_info = debug_messenger_create_info();

            // SAFETY: VK_EXT_debug_utils was enabled at instance creation, and
            // the create-info callback and fields remain valid for this call.
            match unsafe { debug_utils.create_debug_utils_messenger(&debug_info, None) } {
                Ok(messenger) => (Some(debug_utils), Some(messenger)),
                Err(result) => {
                    // SAFETY: instance was created above and no child objects
                    // were created because messenger creation failed.
                    unsafe { instance.destroy_instance(None) };
                    return Err(VulkanError::VulkanCall {
                        operation: "vkCreateDebugUtilsMessengerEXT",
                        result,
                    });
                }
            }
        } else {
            (None, None)
        };

        Ok(Self {
            loader,
            instance,
            debug_utils,
            debug_messenger,
            validation_enabled,
            debug_utils_enabled,
        })
    }

    /// Borrows the raw ash instance for subsequent renderer initialization.
    pub fn raw(&self) -> &ash::Instance {
        &self.instance
    }

    /// Borrows the Entry whose dynamic library owns this instance's dispatch.
    pub(crate) fn entry(&self) -> &ash::Entry {
        self.loader.entry()
    }

    pub fn api_version(&self) -> ApiVersion {
        ApiVersion {
            major: 1,
            minor: 1,
            patch: 0,
        }
    }

    pub fn validation_enabled(&self) -> bool {
        self.validation_enabled
    }

    pub fn debug_utils_enabled(&self) -> bool {
        self.debug_utils_enabled
    }
}

impl Drop for VulkanInstance<'_> {
    fn drop(&mut self) {
        if let (Some(debug_utils), Some(messenger)) =
            (self.debug_utils.as_ref(), self.debug_messenger.take())
        {
            // SAFETY: this messenger belongs to this live instance and is
            // destroyed before the instance itself.
            unsafe { debug_utils.destroy_debug_utils_messenger(messenger, None) };
        }

        // SAFETY: this owner uniquely owns the instance and has already
        // destroyed its debug messenger, if one was created.
        unsafe { self.instance.destroy_instance(None) };
    }
}

fn debug_messenger_create_info() -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
    vk::DebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(
            vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
        )
        .message_type(
            vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
                | vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
        )
        .pfn_user_callback(Some(vulkan_debug_callback))
}

unsafe extern "system" fn vulkan_debug_callback(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    message_types: vk::DebugUtilsMessageTypeFlagsEXT,
    callback_data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    _user_data: *mut std::ffi::c_void,
) -> vk::Bool32 {
    let message = if callback_data.is_null() {
        "Vulkan debug callback received no message data".to_owned()
    } else {
        // SAFETY: Vulkan supplies callback data that remains valid for the
        // duration of this callback invocation.
        let data = unsafe { &*callback_data };
        if data.p_message.is_null() {
            "Vulkan debug callback received a null message".to_owned()
        } else {
            // SAFETY: Vulkan specifies p_message as a null-terminated string.
            unsafe { CStr::from_ptr(data.p_message) }
                .to_string_lossy()
                .into_owned()
        }
    };

    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "[Vulkan {severity:?} {message_types:?}] {message}");
    vk::FALSE
}
