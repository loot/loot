use std::cmp::Ordering;

pub fn get_executable_directory() -> Result<String, loot_rs::Error> {
    Ok(loot_rs::get_executable_directory()?
        .to_string_lossy()
        .into_owned())
}

pub fn compare_filenames(lhs: &str, rhs: &str) -> i32 {
    match loot_rs::compare_filenames(lhs, rhs) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

pub fn get_user_profile_path() -> String {
    loot_rs::get_user_profile_path().map_or_default(|p| p.to_string_lossy().into_owned())
}

pub fn get_local_app_data() -> String {
    loot_rs::get_local_app_data().map_or_default(|p| p.to_string_lossy().into_owned())
}

pub fn find_xbox_gaming_root_paths() -> Vec<String> {
    loot_rs::find_xbox_gaming_root_paths()
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}
