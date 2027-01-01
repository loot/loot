use std::{ffi::OsString, path::PathBuf};

#[cfg(windows)]
pub(crate) use windows::WindowsRegistry as Registry;

#[cfg(not(windows))]
pub(crate) use empty::EmptyRegistry as Registry;

#[cfg(test)]
pub(crate) use tests::TestRegistry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum RegistryRootKey {
    CurrentUser,
    LocalMachine,
}

impl std::fmt::Display for RegistryRootKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegistryRootKey::CurrentUser => write!(f, "HKEY_CURRENT_USER"),
            RegistryRootKey::LocalMachine => write!(f, "HKEY_LOCAL_MACHINE"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RegistryPath {
    root_key: RegistryRootKey,
    sub_key: String,
    value_name: &'static str,
}

impl RegistryPath {
    pub(crate) fn new(
        root_key: RegistryRootKey,
        sub_key: String,
        value_name: &'static str,
    ) -> Self {
        Self {
            root_key,
            sub_key,
            value_name,
        }
    }
}

pub(crate) trait ReadRegistry: std::fmt::Debug {
    fn read_string_value(&self, path: &RegistryPath) -> Option<OsString>;

    fn read_path_value(&self, path: &RegistryPath) -> Option<PathBuf> {
        self.read_string_value(path).map(PathBuf::from)
    }

    fn read_path_values(&self, paths: &[RegistryPath]) -> Vec<PathBuf> {
        paths
            .iter()
            .filter_map(|p| self.read_path_value(p))
            .collect()
    }
}

impl<R: ReadRegistry + ?Sized> ReadRegistry for Box<R> {
    fn read_string_value(&self, path: &RegistryPath) -> Option<OsString> {
        self.as_ref().read_string_value(path)
    }
}

#[cfg(windows)]
mod windows {
    use std::ffi::OsString;

    use super::{ReadRegistry, RegistryPath, RegistryRootKey};

    impl From<RegistryRootKey> for &'static windows_registry::Key {
        fn from(value: RegistryRootKey) -> Self {
            match value {
                RegistryRootKey::CurrentUser => windows_registry::CURRENT_USER,
                RegistryRootKey::LocalMachine => windows_registry::LOCAL_MACHINE,
            }
        }
    }

    #[derive(Debug, Default)]
    pub(crate) struct WindowsRegistry;

    impl ReadRegistry for WindowsRegistry {
        fn read_string_value(&self, path: &RegistryPath) -> Option<OsString> {
            log::trace!(
                "Getting string for registry key, subkey and value: {}, {}, {}",
                path.root_key,
                path.sub_key,
                path.value_name
            );

            let root_key: &'static windows_registry::Key = path.root_key.into();

            // Try opening using the 32-bit Registry view, since most of the
            // Registry keys that LOOT looks up are written by 32-bit
            // applications into that view.
            let key = match root_key.options().read().wow64_32().open(&path.sub_key) {
                Ok(k) => k,
                Err(e) => {
                    // Now try the 64-bit Registry view.
                    log::debug!(
                        "Failed to get string value from 32-bit Registry view, trying 64-bit Registry view. Error was: {e}"
                    );
                    root_key
                        .options()
                        .read()
                        .wow64_64()
                        .open(&path.sub_key)
                        .inspect_err(|e| {
                            log::error!(
                                "Failed to open registry sub-key {}\\{}: {}",
                                path.root_key,
                                path.sub_key,
                                e
                            );
                        })
                        .ok()?
                }
            };

            key.get_hstring(path.value_name)
                .map(|h| h.to_os_string())
                .inspect_err(|e| {
                    log::error!(
                        "Could not read HSTRING value for registry key, subkey and value {}, {}, {}: {}",
                        path.root_key,
                        path.sub_key,
                        path.value_name,
                        e
                    );
                })
                .ok()
        }
    }
}

#[cfg(not(windows))]
mod empty {
    #[derive(Debug, Default)]
    pub(crate) struct EmptyRegistry;

    impl super::ReadRegistry for EmptyRegistry {
        fn read_string_value(&self, _: &super::RegistryPath) -> Option<std::ffi::OsString> {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, ffi::OsString};

    use super::{ReadRegistry, RegistryPath, RegistryRootKey};

    #[derive(Debug, Default)]
    pub(crate) struct TestRegistry {
        string_values: HashMap<RegistryPath, String>,
    }

    impl TestRegistry {
        pub(crate) fn set_string_value(&mut self, path: RegistryPath, value: String) {
            self.string_values.insert(path, value);
        }
    }

    impl ReadRegistry for TestRegistry {
        fn read_string_value(&self, path: &RegistryPath) -> Option<std::ffi::OsString> {
            self.string_values.get(path).map(OsString::from)
        }
    }

    #[test]
    fn test_registry_should_return_configured_string_and_path_values() {
        let path = RegistryPath::new(
            RegistryRootKey::LocalMachine,
            "Software\\Test".to_owned(),
            "InstallLocation",
        );
        let mut registry = TestRegistry::default();
        registry.set_string_value(path.clone(), "C:\\Games\\Test".to_owned());

        assert_eq!(
            registry.read_path_value(&path).unwrap(),
            std::path::PathBuf::from("C:\\Games\\Test")
        );
        assert_eq!(registry.read_path_values(&[path]).len(), 1);
    }
}
