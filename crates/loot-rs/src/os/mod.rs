#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

// TODO: Most of the internals of are_paths_equivalent could probably be
// replaced with the same-file dependency, since that's already in the
// dependency tree through walkdir.

#[cfg(windows)]
pub(crate) use windows::{are_paths_equivalent, program_data_path};

#[cfg(target_os = "linux")]
pub(crate) use linux::are_paths_equivalent;
