use crate::Error;

pub(crate) const LOOT_VERSION_MAJOR: u32 = parse_u32(env!("CARGO_PKG_VERSION_MAJOR"));

pub(crate) const LOOT_VERSION_MINOR: u32 = parse_u32(env!("CARGO_PKG_VERSION_MINOR"));

pub(crate) const LOOT_VERSION_PATCH: u32 = parse_u32(env!("CARGO_PKG_VERSION_PATCH"));

#[expect(
    clippy::as_conversions,
    reason = "Can't convert the u8 to a u32 another way in a const context"
)]
#[expect(
    clippy::indexing_slicing,
    reason = "Can't iterate over the byte values another way in a const context"
)]
const fn parse_u32(value: &str) -> u32 {
    let bytes = value.as_bytes();
    let mut acc = 0;
    let mut i = 0;
    while i < bytes.len() {
        acc = acc * 10 + (bytes[i] - b'0') as u32;
        i += 1;
    }
    acc
}

#[must_use]
pub fn get_loot_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Returns 1 if current LOOT version is greater than given, -1 if less, and 0
/// if equal.
pub fn compare_loot_version(version: &str) -> Result<i8, Error> {
    let parts = version
        .split('.')
        .map(str::parse)
        .collect::<Result<Vec<u32>, _>>();

    let Ok([major, minor, patch]) = parts.as_deref() else {
        return Err(format!(
            "version string \"{version}\" does not have only 3 unsigned integer parts"
        )
        .into());
    };

    #[allow(
        clippy::allow_attributes,
        clippy::absurd_extreme_comparisons,
        reason = "The version part 'constants' may become zero or non-zero over time"
    )]
    if LOOT_VERSION_MAJOR > *major {
        Ok(1)
    } else if LOOT_VERSION_MAJOR < *major {
        Ok(-1)
    } else if LOOT_VERSION_MINOR > *minor {
        Ok(1)
    } else if LOOT_VERSION_MINOR < *minor {
        Ok(-1)
    } else if LOOT_VERSION_PATCH > *patch {
        Ok(1)
    } else if LOOT_VERSION_PATCH < *patch {
        Ok(-1)
    } else {
        Ok(0)
    }
}
