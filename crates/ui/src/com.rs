//! Hand-rolled COM vtables for the handful of shell interfaces we call. windows-sys has
//! no COM wrappers, and pulling the full `windows` crate in for five vtables would cost
//! more compile time and binary size than these ~80 lines.

use std::ffi::c_void;

use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::HBITMAP;
use windows_sys::Win32::UI::Shell::Common::ITEMIDLIST;
use windows_sys::Win32::UI::WindowsAndMessaging::HMENU;

pub const IID_ISHELLFOLDER: GUID = GUID::from_u128(0x000214E6_0000_0000_C000_000000000046);
pub const IID_ICONTEXTMENU: GUID = GUID::from_u128(0x000214E4_0000_0000_C000_000000000046);
pub const IID_ICONTEXTMENU2: GUID = GUID::from_u128(0x000214F4_0000_0000_C000_000000000046);
pub const IID_ICONTEXTMENU3: GUID = GUID::from_u128(0xBCFCE0A0_EC17_11D0_8D10_00A0C90F2719);
pub const IID_IDATAOBJECT: GUID = GUID::from_u128(0x0000010E_0000_0000_C000_000000000046);
pub const IID_IIMAGELIST: GUID = GUID::from_u128(0x46EB5926_582E_4017_9FDF_E8998DAA0950);
pub const IID_ISHELLITEMIMAGEFACTORY: GUID = GUID::from_u128(0xBCC18B79_BA16_442F_80C4_8A59C30C463B);
pub const BHID_SFUIOBJECT: GUID = GUID::from_u128(0x3981E225_F559_11D3_8E3A_00C04F6837D5);
pub const BHID_DATAOBJECT: GUID = GUID::from_u128(0xB8C0BD9F_ED24_455C_83E6_D5390C4FE8C4);

#[repr(C)]
pub struct IUnknownVtbl {
    pub query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    pub release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
pub struct IShellFolderVtbl {
    pub base: IUnknownVtbl,
    _parse_display_name: usize,
    _enum_objects: usize,
    _bind_to_object: usize,
    _bind_to_storage: usize,
    _compare_ids: usize,
    _create_view_object: usize,
    _get_attributes_of: usize,
    pub get_ui_object_of: unsafe extern "system" fn(
        *mut c_void,
        HWND,
        u32,
        *const *const ITEMIDLIST,
        *const GUID,
        *mut u32,
        *mut *mut c_void,
    ) -> HRESULT,
}

#[repr(C)]
pub struct IContextMenuVtbl {
    pub base: IUnknownVtbl,
    pub query_context_menu: unsafe extern "system" fn(*mut c_void, HMENU, u32, u32, u32, u32) -> HRESULT,
    pub invoke_command: unsafe extern "system" fn(*mut c_void, *const c_void) -> HRESULT,
    _get_command_string: usize,
    /// IContextMenu2 only.
    pub handle_menu_msg: unsafe extern "system" fn(*mut c_void, u32, WPARAM, LPARAM) -> HRESULT,
    /// IContextMenu3 only.
    pub handle_menu_msg2: unsafe extern "system" fn(*mut c_void, u32, WPARAM, LPARAM, *mut LRESULT) -> HRESULT,
}

#[repr(C)]
pub struct IShellItemArrayVtbl {
    pub base: IUnknownVtbl,
    pub bind_to_handler: unsafe extern "system" fn(*mut c_void, *mut c_void, *const GUID, *const GUID, *mut *mut c_void) -> HRESULT,
}

/// Thumbnail (or icon) of a shell item, rendered by the same handlers Explorer uses.
#[repr(C)]
pub struct IShellItemImageFactoryVtbl {
    pub base: IUnknownVtbl,
    /// SIZE goes by value: 8 bytes, so it travels in one register on x64 like the C ABI.
    pub get_image: unsafe extern "system" fn(*mut c_void, SIZE, i32, *mut HBITMAP) -> HRESULT,
}

pub const CLSID_SHELLLINK: GUID = GUID::from_u128(0x00021401_0000_0000_C000_000000000046);
pub const IID_ISHELLLINKW: GUID = GUID::from_u128(0x000214F9_0000_0000_C000_000000000046);
pub const IID_IPERSISTFILE: GUID = GUID::from_u128(0x0000010B_0000_0000_C000_000000000046);
pub const CLSID_FILEOPERATION: GUID = GUID::from_u128(0x3AD05575_8857_4850_9277_11B85BDB8E09);
pub const IID_IFILEOPERATION: GUID = GUID::from_u128(0x947AAB5F_0A5C_4C13_B4D6_4BF7836FC9F8);
pub const IID_ISHELLITEM: GUID = GUID::from_u128(0x43826D1E_E718_42EE_BC55_A1E261C37BFE);

/// Shell file operations (Vista+): gives explicit control over Recycle Bin vs permanent
/// delete without relying on live Shift key state inside IContextMenu::InvokeCommand.
#[repr(C)]
pub struct IFileOperationVtbl {
    pub base: IUnknownVtbl,
    _advise: usize,
    _unadvise: usize,
    pub set_operation_flags: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
    _set_progress_message: usize,
    _set_progress_dialog: usize,
    _set_properties: usize,
    pub set_owner_window: unsafe extern "system" fn(*mut c_void, HWND) -> HRESULT,
    _apply_properties_to_item: usize,
    _apply_properties_to_items: usize,
    _rename_item: usize,
    _rename_items: usize,
    _move_item: usize,
    _move_items: usize,
    _copy_item: usize,
    _copy_items: usize,
    pub delete_item: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HRESULT,
    pub delete_items: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
    _new_item: usize,
    pub perform_operations: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    _get_any_operations_aborted: usize,
}

/// Shortcut (.lnk) writer, used by the installer for the Start menu entry.
#[repr(C)]
pub struct IShellLinkWVtbl {
    pub base: IUnknownVtbl,
    _get_path: usize,
    _get_id_list: usize,
    _set_id_list: usize,
    _get_description: usize,
    pub set_description: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    _get_working_directory: usize,
    pub set_working_directory: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    _get_arguments: usize,
    _set_arguments: usize,
    _get_hotkey: usize,
    _set_hotkey: usize,
    _get_show_cmd: usize,
    _set_show_cmd: usize,
    _get_icon_location: usize,
    pub set_icon_location: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT,
    _set_relative_path: usize,
    _resolve: usize,
    pub set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
}

#[repr(C)]
pub struct IPersistFileVtbl {
    pub base: IUnknownVtbl,
    _get_class_id: usize,
    _is_dirty: usize,
    _load: usize,
    pub save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT,
}

/// Owned COM pointer, released on drop.
pub struct Com(pub *mut c_void);

impl Com {
    /// # Safety
    /// `self.0` must point to an object whose vtable starts with `T`'s layout.
    pub unsafe fn vtbl<T>(&self) -> &T {
        unsafe { &**(self.0 as *mut *const T) }
    }

    pub fn query(&self, iid: &GUID) -> Option<Com> {
        let mut out = std::ptr::null_mut();
        let hr = unsafe { (self.vtbl::<IUnknownVtbl>().query_interface)(self.0, iid, &mut out) };
        (hr >= 0 && !out.is_null()).then_some(Com(out))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { (self.vtbl::<IUnknownVtbl>().release)(self.0) };
        }
    }
}
