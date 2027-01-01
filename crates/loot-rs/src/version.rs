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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_u32_should_return_unsigned_int_in_given_string() {
        let input = "29";
        let value = parse_u32(input);

        assert_eq!(29, value);
        assert_eq!(input, value.to_string());
    }

    #[test]
    fn get_loot_version_should_use_version_from_cargo_toml() {
        assert_eq!(env!("CARGO_PKG_VERSION"), get_loot_version());
    }

    mod compare_loot_version {
        use super::*;

        #[test]
        fn should_error_if_given_version_is_not_three_period_separated_unsigned_ints() {
            assert_eq!(
                "version string \"1.0.a\" does not have only 3 unsigned integer parts",
                compare_loot_version("1.0.a").unwrap_err().to_string()
            );

            assert_eq!(
                "version string \"1.0\" does not have only 3 unsigned integer parts",
                compare_loot_version("1.0").unwrap_err().to_string()
            );

            assert_eq!(
                "version string \"1.0.0.0\" does not have only 3 unsigned integer parts",
                compare_loot_version("1.0.0.0").unwrap_err().to_string()
            );
        }

        #[test]
        fn should_return_zero_if_current_and_give_versions_are_equal() {
            let version = format!("{LOOT_VERSION_MAJOR}.{LOOT_VERSION_MINOR}.{LOOT_VERSION_PATCH}");
            assert_eq!(0, compare_loot_version(&version).unwrap());
        }

        #[test]
        fn should_return_positive_1_if_current_patch_is_greater_than_given() {
            let version = format!(
                "{}.{}.{}",
                LOOT_VERSION_MAJOR,
                LOOT_VERSION_MINOR,
                LOOT_VERSION_PATCH - 1
            );
            assert_eq!(1, compare_loot_version(&version).unwrap());
        }

        #[test]
        fn should_return_negative_1_if_current_patch_is_less_than_given() {
            let version = format!(
                "{}.{}.{}",
                LOOT_VERSION_MAJOR,
                LOOT_VERSION_MINOR,
                LOOT_VERSION_PATCH + 1
            );
            assert_eq!(-1, compare_loot_version(&version).unwrap());
        }

        #[test]
        fn should_return_positive_1_if_current_minor_is_greater_than_given() {
            let minor = LOOT_VERSION_MINOR - 1;

            let version = format!("{LOOT_VERSION_MAJOR}.{minor}.{LOOT_VERSION_PATCH}");
            assert_eq!(1, compare_loot_version(&version).unwrap());

            let version = format!(
                "{}.{}.{}",
                LOOT_VERSION_MAJOR,
                minor,
                LOOT_VERSION_PATCH + 1
            );
            assert_eq!(1, compare_loot_version(&version).unwrap());

            if LOOT_VERSION_PATCH > 0 {
                let version = format!(
                    "{}.{}.{}",
                    LOOT_VERSION_MAJOR,
                    minor,
                    LOOT_VERSION_PATCH - 1
                );
                assert_eq!(1, compare_loot_version(&version).unwrap());
            }
        }

        #[test]
        fn should_return_negative_1_if_current_minor_is_less_than_given() {
            let version = format!(
                "{}.{}.{}",
                LOOT_VERSION_MAJOR,
                LOOT_VERSION_MINOR + 1,
                LOOT_VERSION_PATCH
            );
            assert_eq!(-1, compare_loot_version(&version).unwrap());

            let version = format!(
                "{}.{}.{}",
                LOOT_VERSION_MAJOR,
                LOOT_VERSION_MINOR + 1,
                LOOT_VERSION_PATCH + 1
            );
            assert_eq!(-1, compare_loot_version(&version).unwrap());

            if LOOT_VERSION_PATCH > 0 {
                let version = format!(
                    "{}.{}.{}",
                    LOOT_VERSION_MAJOR,
                    LOOT_VERSION_MINOR + 1,
                    LOOT_VERSION_PATCH - 1
                );
                assert_eq!(-1, compare_loot_version(&version).unwrap());
            }
        }

        #[test]
        #[ignore = "LOOT_VERSION_MAJOR is 0"]
        fn should_return_positive_1_if_current_major_is_greater_than_given() {
            #[allow(
                arithmetic_overflow,
                clippy::allow_attributes,
                reason = "LOOT_VERSION_MAJOR is 0, but this test is ignored"
            )]
            let major = LOOT_VERSION_MAJOR - 1;

            let version = format!("{major}.{LOOT_VERSION_MINOR}.{LOOT_VERSION_PATCH}");
            assert_eq!(1, compare_loot_version(&version).unwrap());

            let version = format!(
                "{}.{}.{}",
                major,
                LOOT_VERSION_MINOR + 1,
                LOOT_VERSION_PATCH
            );
            assert_eq!(1, compare_loot_version(&version).unwrap());

            if LOOT_VERSION_MINOR > 0 {
                let version = format!(
                    "{}.{}.{}",
                    major,
                    LOOT_VERSION_MINOR - 1,
                    LOOT_VERSION_PATCH
                );
                assert_eq!(1, compare_loot_version(&version).unwrap());
            }

            let version = format!(
                "{}.{}.{}",
                major,
                LOOT_VERSION_MINOR,
                LOOT_VERSION_PATCH + 1
            );
            assert_eq!(1, compare_loot_version(&version).unwrap());

            if LOOT_VERSION_PATCH > 0 {
                let version = format!(
                    "{}.{}.{}",
                    major,
                    LOOT_VERSION_MINOR,
                    LOOT_VERSION_PATCH - 1
                );
                assert_eq!(1, compare_loot_version(&version).unwrap());
            }
        }

        #[test]
        fn should_return_negative_1_if_current_major_is_less_than_given() {
            let major = LOOT_VERSION_MAJOR + 1;

            let version = format!("{major}.{LOOT_VERSION_MINOR}.{LOOT_VERSION_PATCH}");
            assert_eq!(-1, compare_loot_version(&version).unwrap());

            let version = format!(
                "{}.{}.{}",
                major,
                LOOT_VERSION_MINOR + 1,
                LOOT_VERSION_PATCH
            );
            assert_eq!(-1, compare_loot_version(&version).unwrap());

            if LOOT_VERSION_MINOR > 0 {
                let version = format!(
                    "{}.{}.{}",
                    major,
                    LOOT_VERSION_MINOR - 1,
                    LOOT_VERSION_PATCH
                );
                assert_eq!(-1, compare_loot_version(&version).unwrap());
            }

            let version = format!(
                "{}.{}.{}",
                major,
                LOOT_VERSION_MINOR,
                LOOT_VERSION_PATCH + 1
            );
            assert_eq!(-1, compare_loot_version(&version).unwrap());

            if LOOT_VERSION_PATCH > 0 {
                let version = format!(
                    "{}.{}.{}",
                    major,
                    LOOT_VERSION_MINOR,
                    LOOT_VERSION_PATCH - 1
                );
                assert_eq!(-1, compare_loot_version(&version).unwrap());
            }
        }
    }
}
