use formatx::formatx;
use libloot::metadata::{MessageType, PluginCleaningData, select_message_content};

use crate::Error;
use crate::gettext::{translate, translate_with_plural};
use crate::sourced_message::{MessageSource, SourcedMessage};

pub(super) fn create_dirty_edits_warning(
    cleaning_data: &PluginCleaningData,
    language: &str,
) -> Result<SourcedMessage, Error> {
    let utility = cleaning_data.cleaning_utility();
    let itm_c = cleaning_data.itm_count();
    let ref_c = cleaning_data.deleted_reference_count();
    let nav_c = cleaning_data.deleted_navmesh_count();

    let itm_rec = formatx!(
        translate_with_plural("{0} ITM record", "{0} ITM records", itm_c),
        itm_c
    )?;
    let del_ref = formatx!(
        translate_with_plural("{0} deleted reference", "{0} deleted references", ref_c),
        ref_c
    )?;
    let del_nav = formatx!(
        translate_with_plural("{0} deleted navmesh", "{0} deleted navmeshes", nav_c),
        nav_c
    )?;

    let mut text = if itm_c > 0 && ref_c > 0 && nav_c > 0 {
        formatx!(
            translate("{0} found {1}, {2} and {3}."),
            utility,
            itm_rec,
            del_ref,
            del_nav
        )?
    } else if itm_c == 0 && ref_c == 0 && nav_c == 0 {
        formatx!(translate("{0} found dirty edits."), utility)?
    } else if itm_c == 0 && ref_c > 0 && nav_c > 0 {
        formatx!(
            translate("{0} found {1} and {2}."),
            utility,
            del_ref,
            del_nav
        )?
    } else if itm_c > 0 && ref_c == 0 && nav_c > 0 {
        formatx!(
            translate("{0} found {1} and {2}."),
            utility,
            itm_rec,
            del_nav
        )?
    } else if itm_c > 0 && ref_c > 0 && nav_c == 0 {
        formatx!(
            translate("{0} found {1} and {2}."),
            utility,
            itm_rec,
            del_ref
        )?
    } else if itm_c > 0 {
        formatx!(translate("{0} found {1}."), utility, itm_rec)?
    } else if ref_c > 0 {
        formatx!(translate("{0} found {1}."), utility, del_ref)?
    } else {
        formatx!(translate("{0} found {1}."), utility, del_nav)?
    };

    if let Some(detail) = select_message_content(cleaning_data.detail(), language) {
        text.push(' ');
        text.push_str(detail.text());
    }

    Ok(SourcedMessage {
        message_type: MessageType::Warn,
        source: MessageSource::CleaningMetadata,
        text,
    })
}

#[cfg(test)]
mod tests {
    use libloot::metadata::MessageContent;

    use super::*;

    mod create_dirty_edits_warning {

        use super::*;

        fn cleaning_message(
            itm_count: u32,
            deleted_reference_count: u32,
            deleted_navmesh_count: u32,
            detail: Vec<MessageContent>,
        ) -> SourcedMessage {
            let cleaning_data = PluginCleaningData::new(0x1234_5678, "cleaner".to_owned())
                .with_itm_count(itm_count)
                .with_deleted_reference_count(deleted_reference_count)
                .with_deleted_navmesh_count(deleted_navmesh_count)
                .with_detail(detail)
                .unwrap();

            create_dirty_edits_warning(&cleaning_data, MessageContent::DEFAULT_LANGUAGE).unwrap()
        }

        #[test]
        fn should_output_all_non_zero_counts() {
            let detail = vec![MessageContent::new("detail".to_owned())];

            let message = cleaning_message(2, 10, 30, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 2 ITM records, 10 deleted references and 30 deleted navmeshes. detail",
                message.text
            );

            let message = cleaning_message(0, 0, 0, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!("cleaner found dirty edits. detail", message.text);

            let message = cleaning_message(0, 10, 30, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 10 deleted references and 30 deleted navmeshes. detail",
                message.text
            );

            let message = cleaning_message(0, 0, 30, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!("cleaner found 30 deleted navmeshes. detail", message.text);

            let message = cleaning_message(0, 10, 0, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!("cleaner found 10 deleted references. detail", message.text);

            let message = cleaning_message(2, 0, 30, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 2 ITM records and 30 deleted navmeshes. detail",
                message.text
            );

            let message = cleaning_message(2, 0, 0, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!("cleaner found 2 ITM records. detail", message.text);

            let message = cleaning_message(2, 10, 0, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 2 ITM records and 10 deleted references. detail",
                message.text
            );
        }

        #[test]
        fn should_distinguish_between_singular_and_plural_counts() {
            let detail = vec![MessageContent::new("detail".to_owned())];

            let message = cleaning_message(1, 2, 3, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 1 ITM record, 2 deleted references and 3 deleted navmeshes. detail",
                message.text
            );

            let message = cleaning_message(2, 1, 3, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 2 ITM records, 1 deleted reference and 3 deleted navmeshes. detail",
                message.text
            );

            let message = cleaning_message(3, 2, 1, detail.clone());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 3 ITM records, 2 deleted references and 1 deleted navmesh. detail",
                message.text
            );
        }

        #[test]
        fn should_omit_detail_if_there_is_no_detail_content() {
            let message = cleaning_message(1, 2, 3, Vec::new());

            assert_eq!(MessageType::Warn, message.message_type);
            assert_eq!(
                "cleaner found 1 ITM record, 2 deleted references and 3 deleted navmeshes.",
                message.text
            );
        }
    }
}
