//! Native macOS calls. Each is a few microseconds, so no process spawning.
//! On other OSes these return an error, so the crate still builds and tests
//! anywhere.

#[cfg(target_os = "macos")]
mod imp {
    use std::os::raw::{c_float, c_int, c_void};

    // Private framework (linked from build.rs). Built-in displays only.
    extern "C" {
        fn DisplayServicesGetBrightness(display: u32, brightness: *mut c_float) -> c_int;
        fn DisplayServicesSetBrightness(display: u32, brightness: c_float) -> c_int;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
    }

    #[repr(C)]
    struct PropertyAddress {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreMediaIO", kind = "framework")]
    extern "C" {
        fn CMIOObjectGetPropertyDataSize(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            data_size: *mut u32,
        ) -> i32;
        fn CMIOObjectGetPropertyData(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            data_size: u32,
            data_used: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    const fn fourcc(c: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*c)
    }
    const SYSTEM_OBJECT: u32 = 1;
    const SCOPE_GLOBAL: u32 = fourcc(b"glob");
    const ELEMENT_MAIN: u32 = 0;
    const HARDWARE_DEVICES: u32 = fourcc(b"dev#");
    const DEVICE_IS_RUNNING_SOMEWHERE: u32 = fourcc(b"gone");

    pub fn brightness() -> Result<f32, String> {
        let mut value: c_float = 0.0;
        let rc = unsafe { DisplayServicesGetBrightness(CGMainDisplayID(), &mut value) };
        if rc != 0 {
            return Err("brightness isn't available for this display".into());
        }
        Ok((value * 100.0).clamp(0.0, 100.0))
    }

    pub fn set_brightness(level: f32) -> Result<(), String> {
        let rc = unsafe {
            DisplayServicesSetBrightness(CGMainDisplayID(), (level / 100.0) as c_float)
        };
        if rc != 0 {
            return Err("brightness isn't available for this display".into());
        }
        Ok(())
    }

    /// True when any camera is in use by any app (what the green dot shows).
    pub fn camera_in_use() -> Result<bool, String> {
        let devices_addr = PropertyAddress {
            selector: HARDWARE_DEVICES,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        let mut size: u32 = 0;
        let rc = unsafe {
            CMIOObjectGetPropertyDataSize(
                SYSTEM_OBJECT,
                &devices_addr,
                0,
                std::ptr::null(),
                &mut size,
            )
        };
        if rc != 0 {
            return Err(format!("camera list unavailable ({rc})"));
        }
        let count = size as usize / std::mem::size_of::<u32>();
        if count == 0 {
            return Ok(false);
        }
        let mut devices = vec![0u32; count];
        let mut used: u32 = 0;
        let rc = unsafe {
            CMIOObjectGetPropertyData(
                SYSTEM_OBJECT,
                &devices_addr,
                0,
                std::ptr::null(),
                size,
                &mut used,
                devices.as_mut_ptr() as *mut c_void,
            )
        };
        if rc != 0 {
            return Err(format!("camera list unavailable ({rc})"));
        }
        devices.truncate(used as usize / std::mem::size_of::<u32>());

        let running_addr = PropertyAddress {
            selector: DEVICE_IS_RUNNING_SOMEWHERE,
            scope: SCOPE_GLOBAL,
            element: ELEMENT_MAIN,
        };
        for device in devices {
            let mut running: u32 = 0;
            let mut used: u32 = 0;
            let rc = unsafe {
                CMIOObjectGetPropertyData(
                    device,
                    &running_addr,
                    0,
                    std::ptr::null(),
                    std::mem::size_of::<u32>() as u32,
                    &mut used,
                    &mut running as *mut u32 as *mut c_void,
                )
            };
            if rc == 0 && running != 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    const MSG: &str = "only available on macOS";
    pub fn brightness() -> Result<f32, String> {
        Err(MSG.into())
    }
    pub fn set_brightness(_level: f32) -> Result<(), String> {
        Err(MSG.into())
    }
    pub fn camera_in_use() -> Result<bool, String> {
        Err(MSG.into())
    }
}

pub use imp::*;
