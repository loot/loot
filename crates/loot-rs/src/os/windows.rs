use std::ffi::OsString;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, HANDLE, MAX_PATH};
use windows_sys::Win32::Storage::FileSystem::BY_HANDLE_FILE_INFORMATION;
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;

use crate::{Error, to_usize};

#[derive(Debug)]
enum DriveType {
    DriveUnknown,
    DriveNoRootDir,
    DriveRemovable,
    DriveFixed,
    DriveRemote,
    DriveCdrom,
    DriveRamdisk,
    Unrecognised(u32),
}

impl std::fmt::Display for DriveType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DriveType::DriveUnknown => f.write_str("DRIVE_UNKNOWN"),
            DriveType::DriveNoRootDir => f.write_str("DRIVE_NO_ROOT_DIR"),
            DriveType::DriveRemovable => f.write_str("DRIVE_REMOVABLE"),
            DriveType::DriveFixed => f.write_str("DRIVE_FIXED"),
            DriveType::DriveRemote => f.write_str("DRIVE_REMOTE"),
            DriveType::DriveCdrom => f.write_str("DRIVE_CDROM"),
            DriveType::DriveRamdisk => f.write_str("DRIVE_RAMDISK"),
            DriveType::Unrecognised(n) => write!(f, "unrecognised drive type {n}"),
        }
    }
}

// Integer values are as documented at <https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdrivetypew>.
impl From<u32> for DriveType {
    fn from(value: u32) -> Self {
        match value {
            0 => Self::DriveUnknown,
            1 => Self::DriveNoRootDir,
            2 => Self::DriveRemovable,
            3 => Self::DriveFixed,
            4 => Self::DriveRemote,
            5 => Self::DriveCdrom,
            6 => Self::DriveRamdisk,
            x => Self::Unrecognised(x),
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum UILanguagesSource {
    System,
    User,
}

impl UILanguagesSource {
    fn get_win32_function(
        self,
    ) -> unsafe extern "system" fn(u32, *mut u32, *mut u16, *mut u32) -> i32 {
        use windows_sys::Win32::Globalization::{
            GetSystemPreferredUILanguages, GetUserPreferredUILanguages,
        };
        match self {
            Self::System => GetSystemPreferredUILanguages,
            Self::User => GetUserPreferredUILanguages,
        }
    }
}

impl std::fmt::Display for UILanguagesSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::System => f.write_str("system"),
            Self::User => f.write_str("user"),
        }
    }
}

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
    use windows_sys::Win32::Foundation::{GENERIC_READ, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_READ, OPEN_EXISTING,
    };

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

pub(crate) fn is_dll_loaded(dll_filename: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

    let windows_str: Vec<_> = OsStr::new(dll_filename)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    #[expect(unsafe_code)]
    // SAFETY: The pointer is to a null-terminated wide-character string.
    unsafe {
        !GetModuleHandleW(windows_str.as_ptr()).is_null()
    }
}

#[expect(
    unsafe_code,
    reason = "windows::System::UserProfile::GlobalizationPreferences::Languages() could be used to get this safely, but the windows crate pulls in several more dependencies that aren't used."
)]
fn get_preferred_ui_languages_for_source(source: UILanguagesSource) -> Result<Vec<String>, Error> {
    // Languages are BCP-47 language tags, e.g. "en-GB", "es-AR", "fr-FR"
    use windows_sys::Win32::Globalization::MUI_LANGUAGE_NAME;

    let win32_function = source.get_win32_function();

    // Get the size of the buffer that's needed.
    let mut language_count = 0;
    let mut buffer_size = 0;

    // SAFETY: GetUserPreferredUILanguages is called with valid output pointers
    // for its non-optional pointer parameters.
    let result = unsafe {
        win32_function(
            MUI_LANGUAGE_NAME,
            &raw mut language_count,
            std::ptr::null_mut(),
            &raw mut buffer_size,
        )
    };

    windows_result::BOOL(result).ok().map_err(|e| {
        format!("failed to get size of {source} preferred UI languages buffer: {e}")
    })?;

    // Create and fill the buffer.
    let mut buffer;

    // SAFETY: GetUserPreferredUILanguages is called with the buffer size value
    // that was used to initialise the buffer that's passed in.
    let result = unsafe {
        buffer = vec![0; to_usize(buffer_size)];

        win32_function(
            MUI_LANGUAGE_NAME,
            &raw mut language_count,
            buffer.as_mut_ptr(),
            &raw mut buffer_size,
        )
    };

    windows_result::BOOL(result)
        .ok()
        .map_err(|e| format!("failed to get the {source} preferred UI languages: {e}"))?;

    if language_count == 0 {
        return Ok(Vec::new());
    }

    // We just want the first language, so just get a slice of the buffer until
    // the first null value, and read that as a UTF-16 string.
    // from_string_lossy() is fine here because language tags are ASCII-only.
    let languages = buffer
        .split(|v| *v == 0)
        .map(String::from_utf16_lossy)
        .collect();

    log::debug!("The {source} preferred UI languages are: {languages:?}");

    Ok(languages)
}

pub(crate) fn get_preferred_ui_languages() -> Vec<String> {
    let system_preferred_languages =
        get_preferred_ui_languages_for_source(UILanguagesSource::System).unwrap_or_default();

    let mut preferred_languages =
        get_preferred_ui_languages_for_source(UILanguagesSource::User).unwrap_or_default();

    for language in system_preferred_languages {
        if !preferred_languages.contains(&language) {
            preferred_languages.push(language);
        }
    }

    preferred_languages
}

#[expect(
    unsafe_code,
    reason = "There is currently no way to get this data safely"
)]
fn get_drive_root_paths() -> Result<Vec<PathBuf>, Error> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDriveStringsW};
    use windows_sys::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_RAMDISK};

    // SAFETY: Passing 0 and null is safe, that's how to get the required buffer
    // size, minus the terminating (UTF-16) null character.
    let strings_length = unsafe { GetLogicalDriveStringsW(0, std::ptr::null_mut()) };

    if strings_length == 0 {
        return Err(format!(
            "failed to get the length of the buffer needed to hold all drive root paths: {}",
            std::io::Error::last_os_error()
        )
        .into());
    }

    let buffer_len = strings_length + 1;
    let mut buffer = vec![0u16; to_usize(buffer_len)];
    // SAFETY: The buffer has been allocated to the given length, which includes
    // space for the terminating null character.
    let strings_length = unsafe { GetLogicalDriveStringsW(buffer_len, buffer.as_mut_ptr()) };

    if strings_length == 0 {
        return Err(format!(
            "failed to get all drive root paths: {}",
            std::io::Error::last_os_error()
        )
        .into());
    }

    if to_usize(strings_length) >= buffer.len() {
        return Err("The buffer for drive root paths was too small".into());
    }

    buffer.truncate(to_usize(strings_length));

    let mut paths = Vec::new();
    for drive in buffer.split_inclusive(|x| *x == 0) {
        // Check the drive type to avoid looking up paths on drives
        // that games won't be installed on, like optical disk drives,
        // network drives, floppy disk drives, etc.
        // SAFETY: buffer is a series of null-terminated UTF-16 strings, and
        // drive is one of those strings, including its null terminator, as
        // expected by GetDriveTypeW.
        let drive_type = unsafe { GetDriveTypeW(drive.as_ptr()) };

        let drive_name = PathBuf::from(OsString::from_wide(
            drive.strip_suffix(&[0]).unwrap_or(drive),
        ));

        if drive_type == DRIVE_FIXED || drive_type == DRIVE_RAMDISK {
            paths.push(drive_name);
        } else {
            log::info!(
                "Skipping found drive {} as it is of type {:?}",
                drive_name.display(),
                DriveType::from(drive_type)
            );
        }
    }

    Ok(paths)
}

fn find_xbox_gaming_root_path(drive_root_path: &Path) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;

    const CHAR16_PATH_OFFSET: usize = 4;

    let gaming_root_file_path = drive_root_path.join(".GamingRoot");

    if !gaming_root_file_path.is_file() {
        return None;
    }

    let bytes = match std::fs::read(&gaming_root_file_path) {
        Ok(bytes) => bytes,
        Err(e) => {
            log::error!(
                "Failed to read file at {}: {}",
                gaming_root_file_path.display(),
                e
            );
            return None;
        }
    };

    if log::log_enabled!(log::Level::Debug) {
        log::debug!(
            "Read the following bytes from {}: {:?}",
            gaming_root_file_path.display(),
            bytes
                .iter()
                .map(|byte| format!("{byte:#04x}"))
                .collect::<Vec<_>>()
        );
    }

    let (chunks, remainder) = bytes.as_chunks::<2>();

    if !remainder.is_empty() {
        log::error!(
            "Found a non-even number of bytes in the file at {}, cannot interpret it as UTF-16LE",
            gaming_root_file_path.display()
        );
        return None;
    }

    let content: Vec<u16> = chunks
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();

    let Some(relative_path) = content.get(CHAR16_PATH_OFFSET..content.len() - 1) else {
        log::error!(
            ".GamingRoot content was unexpectedly short at {} u16 long",
            content.len()
        );
        return None;
    };

    if relative_path.contains(&0) {
        log::error!("The relative path read from .GamingRoot contains a nul character");
        return None;
    }

    let relative_path = PathBuf::from(std::ffi::OsString::from_wide(relative_path));
    log::debug!(
        "Read the following relative path from .GamingRoot: {}",
        relative_path.display()
    );

    Some(drive_root_path.join(relative_path))
}

pub(crate) fn find_xbox_gaming_root_paths() -> Vec<PathBuf> {
    match get_drive_root_paths() {
        Ok(drive_root_paths) => drive_root_paths
            .iter()
            .filter_map(|p| find_xbox_gaming_root_path(p))
            .collect(),
        Err(e) => {
            log::error!("Failed to find drive root paths: {e}");
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::assert_ne_empty_slice;

    use super::*;

    #[test]
    fn get_drive_root_paths_should_return_at_least_one_drive() {
        assert_ne_empty_slice!(PathBuf, get_drive_root_paths().unwrap());
    }

    mod find_xbox_gaming_root_path {
        use super::*;
        use tempfile::tempdir;

        fn write_gaming_root_file(drive_root_path: &Path, bytes: &[u8]) {
            std::fs::write(drive_root_path.join(".GamingRoot"), bytes).unwrap();
        }

        #[test]
        fn should_return_none_if_file_does_not_exist() {
            let temp_dir = tempdir().unwrap();

            assert_eq!(None, find_xbox_gaming_root_path(temp_dir.path()));
        }

        #[test]
        fn should_return_none_if_dot_gaming_root_is_a_directory() {
            let temp_dir = tempdir().unwrap();
            std::fs::create_dir_all(temp_dir.path().join(".GamingRoot")).unwrap();

            assert_eq!(None, find_xbox_gaming_root_path(temp_dir.path()));
        }

        #[test]
        fn should_return_none_if_file_has_an_odd_number_of_bytes() {
            let temp_dir = tempdir().unwrap();
            write_gaming_root_file(temp_dir.path(), b"12345678901");

            assert_eq!(None, find_xbox_gaming_root_path(temp_dir.path()));
        }

        #[test]
        fn should_return_none_if_file_is_too_short() {
            let temp_dir = tempdir().unwrap();
            write_gaming_root_file(temp_dir.path(), b"12");

            assert_eq!(None, find_xbox_gaming_root_path(temp_dir.path()));
        }

        #[test]
        fn should_read_the_path_from_the_ninth_byte() {
            let temp_dir = tempdir().unwrap();
            let mut bytes = b"12345678".to_vec();
            bytes.extend("test path\0".encode_utf16().flat_map(u16::to_le_bytes));
            write_gaming_root_file(temp_dir.path(), &bytes);

            assert_eq!(
                Some(temp_dir.path().join("test path")),
                find_xbox_gaming_root_path(temp_dir.path())
            );
        }

        #[test]
        fn should_return_none_if_path_contains_a_nul() {
            let temp_dir = tempdir().unwrap();
            let mut bytes = b"12345678".to_vec();
            bytes.extend("test\0path\0".encode_utf16().flat_map(u16::to_le_bytes));
            write_gaming_root_file(temp_dir.path(), &bytes);

            assert_eq!(None, find_xbox_gaming_root_path(temp_dir.path()));
        }
    }
}
