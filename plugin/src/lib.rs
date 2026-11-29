//! Sp9ceVerb: the unified reverb engine as a plugin on OpenPluginSDK, with a
//! GoodLookinDri editor and a software-rendered 3D decay surface.

#[cfg(target_os = "macos")]
pub mod clap_host;
#[cfg(not(target_os = "macos"))]
pub mod clap_host {
    //! CLAP entry with the SDK's Win32/X11 editor view.
    openplugin::targets::export_clap!(crate::plugin::OnePlugin, editor = crate::gui::make_editor);

    #[cfg(test)]
    mod tests {
        use super::clap_entry;
        use openplugin::targets::clap_abi::*;
        use std::ffi::{c_char, c_void, CStr};

        unsafe extern "C" fn host_ext(_h: *const clap_host, _id: *const c_char) -> *const c_void {
            std::ptr::null()
        }
        unsafe extern "C" fn host_noop(_h: *const clap_host) {}

        #[test]
        fn clap_entry_exposes_gui_for_this_platform() {
            unsafe {
                assert!(clap_entry.init.unwrap()(c"".as_ptr()));
                let factory = clap_entry.get_factory.unwrap()(FACTORY_ID.as_ptr() as *const c_char) as *const clap_plugin_factory;
                assert!(!factory.is_null());
                let desc = (*factory).get_plugin_descriptor.unwrap()(factory, 0);
                let host = clap_host {
                    clap_version: CLAP_VERSION,
                    host_data: std::ptr::null_mut(),
                    name: c"test".as_ptr(),
                    vendor: c"test".as_ptr(),
                    url: c"".as_ptr(),
                    version: c"1".as_ptr(),
                    get_extension: Some(host_ext),
                    request_restart: Some(host_noop),
                    request_process: Some(host_noop),
                    request_callback: Some(host_noop),
                };
                let plugin = (*factory).create_plugin.unwrap()(factory, &host, (*desc).id);
                assert!(!plugin.is_null());
                assert!((*plugin).init.unwrap()(plugin));
                let gui = (*plugin).get_extension.unwrap()(plugin, c"clap.gui".as_ptr()) as *const clap_plugin_gui;
                assert!(!gui.is_null(), "clap.gui extension missing");
                let mut api: *const c_char = std::ptr::null();
                let mut floating = true;
                assert!((*gui).get_preferred_api.unwrap()(plugin, &mut api, &mut floating));
                let expected = if cfg!(windows) { "win32" } else { "x11" };
                assert_eq!(CStr::from_ptr(api).to_str().unwrap(), expected);
                assert!(!floating);
                assert!(!(*plugin).get_extension.unwrap()(plugin, c"clap.params".as_ptr()).is_null());
                assert!(!(*plugin).get_extension.unwrap()(plugin, c"clap.state".as_ptr()).is_null());
                (*plugin).destroy.unwrap()(plugin);
            }
        }
    }
}
#[cfg(target_os = "macos")]
pub mod cocoa;
pub mod gui;
pub mod lv2_host;
pub mod plugin;
pub mod presets;
pub mod shell_host;

pub use plugin::{OnePlugin, Shared};

