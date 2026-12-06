use encoding_rs::WINDOWS_1252;

use crate::Error;

pub fn to_windows_1252(text: &str) -> Result<Vec<u8>, Error> {
    let (encoded, _, unmappable) = WINDOWS_1252.encode(text);

    if unmappable {
        Err(
            format!("text contains characters that cannot be mapped to Windows-1252: {text}")
                .into(),
        )
    } else {
        Ok(encoded.to_vec())
    }
}

#[must_use]
pub fn from_windows_1252(text: &[u8]) -> String {
    // Although 0x81, 0x8D, 0x8F, 0x90 and 0x9D are unused according to some
    // references, they get mapped to C1 control characters, so I don't think
    // this can ever actually encounter malformed sequences.
    WINDOWS_1252
        .decode_without_bom_handling(text)
        .0
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod to_windows_1252 {
        use super::*;

        #[test]
        fn to_windows_1252_turns_utf8_into_windows_1252() {
            assert_eq!(b"\xC0".as_slice(), to_windows_1252("À").unwrap());
        }

        #[test]
        fn to_windows_1252_errors_if_there_are_unmappable_characters() {
            assert_eq!(
                "text contains characters that cannot be mapped to Windows-1252: aЖ",
                to_windows_1252("aЖ").unwrap_err().to_string()
            );
        }
    }

    mod from_windows_1252 {
        use super::*;

        #[test]
        fn from_windows_1252_turns_windows_1252_to_utf8() {
            assert_eq!("aÀ", from_windows_1252(b"a\xC0"));
        }

        #[test]
        fn from_windows_1252_maps_unused_bytes_to_c1_control_characters() {
            assert_eq!(
                "a\u{81}\u{8D}\u{8F}\u{90}\u{9D}",
                from_windows_1252(b"a\x81\x8D\x8F\x90\x9D")
            );
        }
    }
}
