use std::ffi::OsString;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{GENERIC_READ, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_READ, OPEN_EXISTING,
};

use crate::Error;

pub(crate) fn are_paths_equivalent(lhs: &Path, rhs: &Path) -> bool {
    if lhs == rhs {
        return true;
    }

    let Some(lhs_info) = get_directory_info(lhs) else {
        return false;
    };

    let Some(rhs_info) = get_directory_info(rhs) else {
        return false;
    };

    lhs_info.dwVolumeSerialNumber == rhs_info.dwVolumeSerialNumber
        && lhs_info.nFileIndexHigh == rhs_info.nFileIndexHigh
        && lhs_info.nFileIndexLow == rhs_info.nFileIndexLow
}

fn get_directory_info(dir_path: &Path) -> Option<BY_HANDLE_FILE_INFORMATION> {
    use std::os::windows::ffi::OsStrExt;

    let mut windows_path: Vec<_> = dir_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    #[expect(
        unsafe_code,
        reason = "There is currently no way to get this data safely"
    )]
    // SAFETY: This is safe because the path buffer is null-terminated and
    // valid until the end of the block.
    let handle = unsafe {
        windows_sys::Win32::Storage::FileSystem::CreateFileW(
            windows_path.as_mut_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            std::ptr::null_mut(),
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return None;
    }

    let info = get_file_info(&handle);

    // Ignore the error because there's nothing to be done if closing the
    // handle fails.
    #[expect(unsafe_code)]
    // SAFETY: This is safe because the handle is valid at this point.
    let _ = unsafe { windows_sys::Win32::Foundation::CloseHandle(handle) };

    info
}

fn get_file_info(handle: &HANDLE) -> Option<BY_HANDLE_FILE_INFORMATION> {
    use windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandle;

    let mut info = BY_HANDLE_FILE_INFORMATION::default();

    #[expect(
        unsafe_code,
        reason = "There is currently no way to get this data safely"
    )]
    // SAFETY: This is safe because the file handles and the info struct
    // pointers are all valid until this function exits.
    let result = unsafe { GetFileInformationByHandle(*handle, &raw mut info) };

    (result != 0).then_some(info)
}

#[expect(
    unsafe_code,
    reason = "There is currently no way to get this data safely"
)]
pub(crate) fn program_data_path() -> Result<PathBuf, Error> {
    use std::os::windows::ffi::OsStringExt;

    use windows_strings::PWSTR;
    use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramData, SHGetKnownFolderPath};

    let mut pwstr: windows_sys::core::PWSTR = std::ptr::null_mut();
    // SAFETY: There's nothing unsafe about calling SHGetKnownFolderPath()
    // with these arguments.
    let result = unsafe {
        SHGetKnownFolderPath(
            &FOLDERID_ProgramData,
            0,
            std::ptr::null_mut(),
            &raw mut pwstr,
        )
    };

    windows_result::HRESULT(result).ok()?;

    let pwstr = PWSTR::from_raw(pwstr);

    // SAFETY: The pointer was initialised to 0 and then SHGetKnownFolderPath
    // set it to the address of a null-terminated string.
    let wide_slice = unsafe { pwstr.as_wide() };

    let program_data_path = PathBuf::from(OsString::from_wide(wide_slice));

    // SAFETY: This is safe because CoTaskMemFree() is being used with a
    // pointer to memory that was allocated by SHGetKnownFolderPath().
    unsafe {
        // Now free the pwstr as documented here:
        // <https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath>
        windows_sys::Win32::System::Com::CoTaskMemFree(pwstr.as_ptr().cast());
    }

    Ok(program_data_path)
}
