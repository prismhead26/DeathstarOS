//! Native macOS calls: brightness, camera use, and sound. Each takes
//! microseconds and starts no process, so polling them is nearly free.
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

    // ---- CoreAudio: sound without starting a process ----

    #[link(name = "CoreAudio", kind = "framework")]
    #[link(name = "AudioToolbox", kind = "framework")] // serves the virtual main volume
    extern "C" {
        fn AudioObjectHasProperty(object: u32, address: *const PropertyAddress) -> u8;
        fn AudioObjectIsPropertySettable(
            object: u32,
            address: *const PropertyAddress,
            settable: *mut u8,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            data_size: *mut u32,
            data: *mut c_void,
        ) -> i32;
        fn AudioObjectSetPropertyData(
            object: u32,
            address: *const PropertyAddress,
            qualifier_size: u32,
            qualifier: *const c_void,
            data_size: u32,
            data: *const c_void,
        ) -> i32;
    }

    const AUDIO_SYSTEM_OBJECT: u32 = 1;
    const DEFAULT_OUTPUT: u32 = fourcc(b"dOut");
    const DEFAULT_INPUT: u32 = fourcc(b"dIn ");
    const SCOPE_OUTPUT: u32 = fourcc(b"outp");
    const SCOPE_INPUT: u32 = fourcc(b"inpt");
    const VIRTUAL_MAIN_VOLUME: u32 = fourcc(b"vmvc");
    const VOLUME_SCALAR: u32 = fourcc(b"volm");
    const MUTE: u32 = fourcc(b"mute");

    fn addr(selector: u32, scope: u32, element: u32) -> PropertyAddress {
        PropertyAddress { selector, scope, element }
    }

    fn has(obj: u32, a: &PropertyAddress) -> bool {
        unsafe { AudioObjectHasProperty(obj, a) != 0 }
    }

    fn settable(obj: u32, a: &PropertyAddress) -> bool {
        let mut s: u8 = 0;
        has(obj, a) && unsafe { AudioObjectIsPropertySettable(obj, a, &mut s) } == 0 && s != 0
    }

    fn get<T: Default + Copy>(obj: u32, a: &PropertyAddress) -> Option<T> {
        if !has(obj, a) {
            return None;
        }
        let mut value = T::default();
        let mut size = std::mem::size_of::<T>() as u32;
        let rc = unsafe {
            AudioObjectGetPropertyData(
                obj,
                a,
                0,
                std::ptr::null(),
                &mut size,
                &mut value as *mut T as *mut c_void,
            )
        };
        (rc == 0).then_some(value)
    }

    fn set<T: Copy>(obj: u32, a: &PropertyAddress, value: T) -> bool {
        let rc = unsafe {
            AudioObjectSetPropertyData(
                obj,
                a,
                0,
                std::ptr::null(),
                std::mem::size_of::<T>() as u32,
                &value as *const T as *const c_void,
            )
        };
        rc == 0
    }

    fn default_device(selector: u32) -> Option<u32> {
        get::<u32>(AUDIO_SYSTEM_OBJECT, &addr(selector, SCOPE_GLOBAL, ELEMENT_MAIN))
            .filter(|id| *id != 0)
    }

    /// 0–1. Tries the device's main volume, then per-channel volumes.
    fn read_volume(dev: u32, scope: u32) -> Option<f32> {
        if let Some(v) = get::<f32>(dev, &addr(VIRTUAL_MAIN_VOLUME, scope, ELEMENT_MAIN)) {
            return Some(v);
        }
        if let Some(v) = get::<f32>(dev, &addr(VOLUME_SCALAR, scope, ELEMENT_MAIN)) {
            return Some(v);
        }
        let channels: Vec<f32> = [1, 2]
            .iter()
            .filter_map(|ch| get::<f32>(dev, &addr(VOLUME_SCALAR, scope, *ch)))
            .collect();
        (!channels.is_empty()).then(|| channels.iter().sum::<f32>() / channels.len() as f32)
    }

    fn write_volume(dev: u32, scope: u32, v: f32) -> Result<(), String> {
        let v = v.clamp(0.0, 1.0);
        for a in [
            addr(VIRTUAL_MAIN_VOLUME, scope, ELEMENT_MAIN),
            addr(VOLUME_SCALAR, scope, ELEMENT_MAIN),
        ] {
            if settable(dev, &a) {
                return if set(dev, &a, v) { Ok(()) } else { Err("couldn't change the volume".into()) };
            }
        }
        let mut any = false;
        for ch in [1, 2] {
            let a = addr(VOLUME_SCALAR, scope, ch);
            if settable(dev, &a) {
                any |= set(dev, &a, v);
            }
        }
        if any { Ok(()) } else { Err("this device has no volume control".into()) }
    }

    pub fn audio() -> Result<crate::parse::VolumeSettings, String> {
        let out = default_device(DEFAULT_OUTPUT).ok_or("no sound output device")?;
        let output_muted = get::<u32>(out, &addr(MUTE, SCOPE_OUTPUT, ELEMENT_MAIN)).unwrap_or(0) != 0;
        let output_volume = read_volume(out, SCOPE_OUTPUT).map(|v| (v * 100.0).round());
        let input_volume = default_device(DEFAULT_INPUT)
            .and_then(|i| read_volume(i, SCOPE_INPUT))
            .map(|v| (v * 100.0).round());
        Ok(crate::parse::VolumeSettings { output_volume, input_volume, output_muted })
    }

    pub fn set_output_volume(percent: f32) -> Result<(), String> {
        let out = default_device(DEFAULT_OUTPUT).ok_or("no sound output device")?;
        write_volume(out, SCOPE_OUTPUT, percent / 100.0)
    }

    pub fn set_output_muted(muted: bool) -> Result<(), String> {
        let out = default_device(DEFAULT_OUTPUT).ok_or("no sound output device")?;
        let a = addr(MUTE, SCOPE_OUTPUT, ELEMENT_MAIN);
        if settable(out, &a) && set(out, &a, muted as u32) {
            Ok(())
        } else {
            Err("this device can't be muted".into())
        }
    }

    pub fn set_input_volume(percent: f32) -> Result<(), String> {
        let input = default_device(DEFAULT_INPUT).ok_or("no microphone")?;
        write_volume(input, SCOPE_INPUT, percent / 100.0)
    }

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
    pub fn audio() -> Result<crate::parse::VolumeSettings, String> {
        Err(MSG.into())
    }
    pub fn set_output_volume(_percent: f32) -> Result<(), String> {
        Err(MSG.into())
    }
    pub fn set_output_muted(_muted: bool) -> Result<(), String> {
        Err(MSG.into())
    }
    pub fn set_input_volume(_percent: f32) -> Result<(), String> {
        Err(MSG.into())
    }
}

pub use imp::*;
