use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::core::{GUID, HRESULT, PCWSTR};
use windows_sys::Win32::Foundation::{HWND, S_FALSE, S_OK};
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};

// {56FDF344-FD6D-11d0-958A-006097C9A090}
const CLSID_TASKBAR_LIST: GUID = GUID {
    data1: 0x56FDF344,
    data2: 0xFD6D,
    data3: 0x11d0,
    data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90],
};

// {ea1afb91-9e28-4b86-90e9-9e9f8a5eefaf}
const IID_ITASKBAR_LIST3: GUID = GUID {
    data1: 0xEA1AFB91,
    data2: 0x9E28,
    data3: 0x4B86,
    data4: [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF],
};

const TBPF_NOPROGRESS: i32 = 0x0;
const TBPF_INDETERMINATE: i32 = 0x1;
const TBPF_NORMAL: i32 = 0x2;
const TBPF_ERROR: i32 = 0x4;
const TBPF_PAUSED: i32 = 0x8;

#[repr(C)]
struct ComObject {
    vtbl: *const *const c_void,
}

pub struct TaskbarProgress {
    hwnd: isize,
    ptr: *mut ComObject,
    com_initialized: bool,
}

unsafe fn create_taskbar_list3() -> *mut ComObject {
    let mut raw: *mut c_void = ptr::null_mut();
    let hr = CoCreateInstance(
        &CLSID_TASKBAR_LIST,
        ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &IID_ITASKBAR_LIST3,
        &mut raw,
    );
    if hr >= 0 && !raw.is_null() {
        let obj = raw as *mut ComObject;
        // ITaskbarList::HrInit is slot 3
        let hr_init: unsafe extern "system" fn(*mut c_void) -> HRESULT =
            std::mem::transmute(*(*obj).vtbl.add(3));
        if hr_init(raw) >= 0 {
            return obj;
        }
        let release: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*(*obj).vtbl.add(2));
        release(raw);
    }
    ptr::null_mut()
}

impl TaskbarProgress {
    pub fn new(hwnd: isize) -> Self {
        unsafe {
            let co_hr = CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let com_initialized = co_hr == S_OK || co_hr == S_FALSE;
            let obj = create_taskbar_list3();
            Self {
                hwnd,
                ptr: obj,
                com_initialized,
            }
        }
    }

    pub fn rebind(&mut self) {
        unsafe {
            if !self.ptr.is_null() {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    std::mem::transmute(*(*self.ptr).vtbl.add(2));
                release(self.ptr as *mut c_void);
                self.ptr = ptr::null_mut();
            }
            self.ptr = create_taskbar_list3();
        }
    }

    pub fn set_tooltip(&self, tip: &str) {
        if self.ptr.is_null() || self.hwnd == 0 {
            return;
        }
        let wide: Vec<u16> = OsStr::new(tip)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            // ITaskbarList3::SetThumbnailTooltip is slot 19
            let set_tip: unsafe extern "system" fn(*mut c_void, HWND, PCWSTR) -> HRESULT =
                std::mem::transmute(*(*self.ptr).vtbl.add(19));
            let _ = set_tip(self.ptr as *mut c_void, self.hwnd as HWND, wide.as_ptr());
        }
    }

    /// Sets taskbar progress and state:
    /// `0 = NoProgress`, `1 = Normal`, `2 = Paused`, `3 = Error`, `4 = Indeterminate`.
    pub fn set_progress(&self, completed: u64, total: u64, state: u8) {
        if self.ptr.is_null() || self.hwnd == 0 {
            return;
        }
        let tbp_flag = match state {
            1 => TBPF_NORMAL,
            2 => TBPF_PAUSED,
            3 => TBPF_ERROR,
            4 => TBPF_INDETERMINATE,
            _ => TBPF_NOPROGRESS,
        };
        unsafe {
            let hwnd = self.hwnd as HWND;
            if matches!(state, 1..=3) {
                // ITaskbarList3::SetProgressValue is slot 9
                let set_value: unsafe extern "system" fn(*mut c_void, HWND, u64, u64) -> HRESULT =
                    std::mem::transmute(*(*self.ptr).vtbl.add(9));
                let _ = set_value(self.ptr as *mut c_void, hwnd, completed, total.max(1));
            }
            // ITaskbarList3::SetProgressState is slot 10
            let set_state: unsafe extern "system" fn(*mut c_void, HWND, i32) -> HRESULT =
                std::mem::transmute(*(*self.ptr).vtbl.add(10));
            let _ = set_state(self.ptr as *mut c_void, hwnd, tbp_flag);
        }
    }
}

impl Drop for TaskbarProgress {
    fn drop(&mut self) {
        unsafe {
            if !self.ptr.is_null() {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    std::mem::transmute(*(*self.ptr).vtbl.add(2));
                release(self.ptr as *mut c_void);
                self.ptr = ptr::null_mut();
            }
            if self.com_initialized {
                CoUninitialize();
                self.com_initialized = false;
            }
        }
    }
}
