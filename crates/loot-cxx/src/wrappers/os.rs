use std::cmp::Ordering;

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
