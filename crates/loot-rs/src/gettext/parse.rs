use std::{
    collections::HashMap,
    io::{Cursor, Read, Seek, SeekFrom},
    path::Path,
};

use crate::{Error, gettext::plural_forms::parse_plural_forms};

use super::plural_forms::PluralForms;

const GETTEXT_MO_MAGIC_LE: [u8; 4] = [0xDE, 0x12, 0x04, 0x95];
#[expect(
    clippy::big_endian_bytes,
    reason = "MO files can be big-endian, the order of the magic bytes indicates the endianness of the file"
)]
const GETTEXT_MO_MAGIC_BE: [u8; 4] = u32::from_le_bytes(GETTEXT_MO_MAGIC_LE).to_be_bytes();

#[derive(Clone, Copy)]
enum Endianness {
    BigEndian,
    LittleEndian,
}

struct TranslationPair {
    // If there's a context, the original field will actually be the context string followed by an EOT byte (0x04) followed by the original string.
    original: Vec<u8>,
    translation: Vec<u8>,
}

#[derive(Debug)]
struct MoHeader {
    encoding: Vec<u8>,
    language: Vec<u8>,
    plural_forms: Vec<u8>,
}

struct Message {
    original: String,
    translations: Vec<String>,
}

#[derive(Debug)]
pub(super) struct Translations {
    pub(super) language: Vec<u8>,
    pub(super) plural_forms: Option<PluralForms>,
    pub(super) messages: HashMap<String, Vec<String>>,
}

fn mo_endianness(magic_bytes: [u8; 4]) -> Result<Endianness, Error> {
    if magic_bytes == GETTEXT_MO_MAGIC_LE {
        Ok(Endianness::LittleEndian)
    } else if magic_bytes == GETTEXT_MO_MAGIC_BE {
        Ok(Endianness::BigEndian)
    } else {
        Err(format!("Unrecognised magic bytes {magic_bytes:?}").into())
    }
}

fn as_u32(bytes: [u8; 4], endianness: Endianness) -> u32 {
    match endianness {
        #[expect(clippy::big_endian_bytes, reason = "MO files can be big-endian")]
        Endianness::BigEndian => u32::from_be_bytes(bytes),
        Endianness::LittleEndian => u32::from_le_bytes(bytes),
    }
}

#[expect(
    clippy::as_conversions,
    reason = "A compile-time assertion ensures that this conversion will be lossless on all relevant target platforms"
)]
pub(super) const fn to_usize(value: u32) -> usize {
    // Error at compile time if this conversion isn't lossless.
    const _: () = assert!(u32::BITS <= usize::BITS, "cannot fit a u32 into a usize!");
    value as usize
}

fn read_bytes(
    cursor: &mut Cursor<Vec<u8>>,
    endianness: Endianness,
    offset: u32,
) -> Result<Vec<u8>, Error> {
    cursor.seek(SeekFrom::Start(offset.into()))?;

    let mut u32_bytes = [0u8; 4];
    cursor.read_exact(&mut u32_bytes)?;
    let length = as_u32(u32_bytes, endianness);

    cursor.read_exact(&mut u32_bytes)?;
    let position = as_u32(u32_bytes, endianness);

    let mut bytes = vec![0u8; to_usize(length)];
    cursor.seek(SeekFrom::Start(position.into()))?;
    cursor.read_exact(&mut bytes)?;

    Ok(bytes)
}

fn read_translation_pair(
    cursor: &mut Cursor<Vec<u8>>,
    endianness: Endianness,
    original_offset: u32,
    translation_offset: u32,
) -> Result<TranslationPair, Error> {
    let original = read_bytes(cursor, endianness, original_offset)?;
    let translation = read_bytes(cursor, endianness, translation_offset)?;

    Ok(TranslationPair {
        original,
        translation,
    })
}

fn parse_mo_header(
    cursor: &mut Cursor<Vec<u8>>,
    endianness: Endianness,
    original_offset: u32,
    translation_offset: u32,
) -> Result<MoHeader, Error> {
    let msg_bytes = read_translation_pair(cursor, endianness, original_offset, translation_offset)?;

    if !msg_bytes.original.is_empty() {
        return Err("The MO file header's original string was not empty".into());
    }

    let headers: HashMap<&[u8], &[u8]> = msg_bytes
        .translation
        .split(|b| b == &b'\n')
        .filter_map(|l| {
            let mut parts = l.splitn(2, |b| b == &b':');
            let key = parts.next()?.trim_ascii();
            let value = parts.next()?.trim_ascii();
            Some((key, value))
        })
        .collect();

    let content_type = headers
        .get(b"Content-Type".as_slice())
        .ok_or("Content-Type is missing")?;

    let needle = b"charset=".as_slice();
    let encoding = content_type
        .windows(needle.len())
        .position(|w| w == needle)
        .and_then(|i| content_type.get(i + needle.len()..))
        .ok_or("Content-Type charset is missing")?
        .to_vec();

    let language = headers
        .get(b"Language".as_slice())
        .ok_or("Language is missing")?
        .to_vec();

    let plural_forms = headers
        .get(b"Plural-Forms".as_slice())
        .map_or_else(Vec::new, |s| s.to_vec());

    Ok(MoHeader {
        encoding,
        language,
        plural_forms,
    })
}

fn split_plurals(mut translation_pair: TranslationPair) -> Result<Message, Error> {
    // Where there are plurals, the singular and plural forms appear in sequence, separated by a null byte. Only the singular is needed from the original string.
    if let Some(id_null_pos) = translation_pair.original.iter().position(|b| *b == 0) {
        translation_pair.original.truncate(id_null_pos);
    }

    let original = String::from_utf8(translation_pair.original)?;

    let translations = translation_pair
        .translation
        .split(|b| *b == 0)
        .map(|s| String::from_utf8(s.to_vec()))
        .collect::<Result<_, _>>()?;

    Ok(Message {
        original,
        translations,
    })
}

// See <https://www.gnu.org/software/gettext/manual/html_node/MO-Files.html>
// Adapted from my library <https://github.com/Ortham/jed-gettext-parser/blob/master/jedGettextParser.js>
pub(super) fn parse_mo_file(file_path: &Path) -> Result<Translations, Error> {
    let content = std::fs::read(file_path)?;
    let mut cursor = Cursor::new(content);

    let mut u32_bytes = [0u8; 4];
    cursor.read_exact(&mut u32_bytes)?;
    let endianness = mo_endianness(u32_bytes)?;

    // Read but ignore file format revision field.
    cursor.seek_relative(4)?;

    cursor.read_exact(&mut u32_bytes)?;
    let strings_count = as_u32(u32_bytes, endianness);

    cursor.read_exact(&mut u32_bytes)?;
    let mut original_offset = as_u32(u32_bytes, endianness);

    cursor.read_exact(&mut u32_bytes)?;
    let mut translation_offset = as_u32(u32_bytes, endianness);

    let mo_header = parse_mo_header(&mut cursor, endianness, original_offset, translation_offset)?;

    if !mo_header.encoding.eq_ignore_ascii_case(b"utf-8") {
        return Err(format!("Encoding is not utf-8: {:?}", mo_header.encoding).into());
    }

    original_offset += 8;
    translation_offset += 8;

    let mut messages = HashMap::new();
    for _ in 1..strings_count {
        let translation_pair =
            read_translation_pair(&mut cursor, endianness, original_offset, translation_offset)?;

        let message = split_plurals(translation_pair)?;

        messages.insert(message.original, message.translations);

        original_offset += 8;
        translation_offset += 8;
    }

    let plural_forms = if mo_header.plural_forms.is_empty() {
        None
    } else {
        Some(parse_plural_forms(&mo_header.plural_forms)?)
    };

    Ok(Translations {
        language: mo_header.language,
        plural_forms,
        messages,
    })
}

#[cfg(test)]
mod tests {
    use crate::gettext::plural_forms::{BinaryOperator, Expression};

    use super::*;

    mod parse_mo_file {
        use super::*;
        #[test]
        fn parse_mo_file_should_succeed_for_all_supported_languages() {
            let l10n_path = Path::new("../../resources/l10n");
            let languages = std::fs::read_dir(l10n_path)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.file_name())
                .filter(|f| f != "en");

            for language in languages {
                let file_path = l10n_path.join(&language).join("LC_MESSAGES/loot.mo");
                let translations = parse_mo_file(&file_path).unwrap();

                assert!(
                    translations
                        .language
                        .starts_with(language.to_str().unwrap().as_bytes())
                );
                assert_ne!(HashMap::new(), translations.messages);
            }
        }

        #[test]
        fn parse_mo_file_should_correctly_parse_utf8_translations_and_plural_forms() {
            let path = Path::new("../../resources/l10n/fr/LC_MESSAGES/loot.mo");

            let translations = parse_mo_file(path).unwrap();

            assert_eq!(
                translations.messages.get("Hide version numbers"),
                Some(&vec![String::from("Masquer les numéros de version")])
            );

            assert_eq!(
                translations.plural_forms,
                Some(PluralForms {
                    nplurals: 2,
                    plural: Expression::Binary {
                        lhs: Box::new(Expression::N),
                        operator: BinaryOperator::GreaterThan,
                        rhs: Box::new(Expression::Number(1))
                    }
                })
            );
        }
    }
}
