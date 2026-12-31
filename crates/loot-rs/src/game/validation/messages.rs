use formatx::formatx;
use libloot::metadata::{
    File, MessageContent, MessageType, PluginCleaningData, select_message_content,
};

use crate::game::{GameId, PluginInspector};
use crate::gettext::translate;
use crate::sourced_message::{MessageSource, SourcedMessage, escape_markdown_ascii_punctuation};
use crate::str::ends_with_ignore_ascii_case;
use crate::{Error, translate_with_plural};

use super::ActivePluginCounts;

pub(super) const SAFE_MAX_ACTIVE_FULL_PLUGINS: u32 = 255;
pub(super) const MWSE_SAFE_MAX_ACTIVE_FULL_PLUGINS: u32 = 1023;
pub(super) const SAFE_MAX_ACTIVE_MEDIUM_PLUGINS: u32 = 255;
pub(super) const SAFE_MAX_ACTIVE_LIGHT_PLUGINS: u32 = 4096;

fn escape_file_name(file: &File) -> String {
    escape_markdown_ascii_punctuation(file.name().as_str())
}

pub(super) fn create_missing_master_message(
    plugin_name: &str,
    master_name: &str,
    message_type: MessageType,
) -> Result<SourcedMessage, Error> {
    log::error!("\"{plugin_name}\" requires \"{master_name}\", but it is missing.");

    let text = formatx!(
        translate("This plugin requires \"{0}\" to be installed, but it is missing."),
        master_name
    )?;

    Ok(SourcedMessage::from_plain_text(
        message_type,
        MessageSource::MissingMaster,
        &text,
    ))
}

pub(super) fn create_inactive_master_message(
    plugin_name: &str,
    master_name: &str,
) -> Result<SourcedMessage, Error> {
    log::error!("\"{plugin_name}\" requires \"{master_name}\", but it is inactive.");

    let text = formatx!(
        translate("This plugin requires \"{0}\" to be active, but it is inactive."),
        master_name
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::InactiveMaster,
        &text,
    ))
}

pub(super) fn create_missing_requirement_message(
    plugin_name: &str,
    requirement: &File,
    language: &str,
) -> Result<(SourcedMessage, String), Error> {
    log::error!(
        "\"{}\" requires \"{}\" but it is missing. {}",
        plugin_name,
        requirement.name(),
        select_message_content(requirement.detail(), MessageContent::DEFAULT_LANGUAGE)
            .map_or("", MessageContent::text)
    );

    let (localised_text, name_used) =
        if let Some(display_name) = requirement.display_name().filter(|name| !name.is_empty()) {
            let text = formatx!(
                translate("This plugin requires {0} to be installed, but it is missing."),
                display_name
            )?;
            (text, display_name.to_owned())
        } else {
            let name = escape_file_name(requirement);
            let text = formatx!(
                translate("This plugin requires \"{0}\" to be installed, but it is missing."),
                name,
            )?;
            (text, name)
        };

    let text = select_message_content(requirement.detail(), language).map_or_else(
        || localised_text.clone(),
        |detail| format!("{localised_text} {}", detail.text()),
    );

    Ok((
        SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::RequirementMetadata,
            text,
        ),
        name_used,
    ))
}

pub(super) fn create_present_incompatibility_message(
    plugin_name: &str,
    incompatibility: &File,
    language: &str,
) -> Result<(SourcedMessage, String), Error> {
    log::error!(
        "\"{}\" is incompatible with \"{}\", but both are present. {}",
        plugin_name,
        incompatibility.name(),
        select_message_content(incompatibility.detail(), MessageContent::DEFAULT_LANGUAGE)
            .map_or("", MessageContent::text)
    );

    let (localised_text, name_used) = if let Some(display_name) = incompatibility
        .display_name()
        .filter(|name| !name.is_empty())
    {
        let text = formatx!(
            translate("This plugin is incompatible with {0}, but both are present."),
            display_name
        )?;
        (text, display_name.to_owned())
    } else {
        let name = escape_file_name(incompatibility);
        let text = formatx!(
            translate("This plugin is incompatible with \"{0}\", but both are present."),
            escape_file_name(incompatibility)
        )?;
        (text, name)
    };

    let text = select_message_content(incompatibility.detail(), language).map_or_else(
        || localised_text.clone(),
        |detail| format!("{localised_text} {}", detail.text()),
    );

    Ok((
        SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::IncompatibilityMetadata,
            text,
        ),
        name_used,
    ))
}

pub(super) fn create_light_master_with_non_master_master_message(
    plugin_name: &str,
    master_name: &str,
    game_id: GameId,
) -> Result<SourcedMessage, Error> {
    log::error!(
        "\"{plugin_name}\" is a light master and requires the non-master plugin \"{master_name}\". This can cause issues in-game, and sorting will fail while this plugin is installed."
    );

    let text = if game_id == GameId::Starfield {
        translate(
            "This plugin is a small master and requires the non-master plugin \"{0}\". This can cause issues in-game, and sorting will fail while this plugin is installed.",
        )
    } else {
        translate(
            "This plugin is a light master and requires the non-master plugin \"{0}\". This can cause issues in-game, and sorting will fail while this plugin is installed.",
        )
    };

    let text = formatx!(text, master_name)?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::LightPluginRequiresNonMaster,
        &text,
    ))
}

pub(super) fn create_invalid_light_plugin_message(plugin_name: &str) -> SourcedMessage {
    log::error!(
        "\"{plugin_name}\" contains records that have FormIDs outside the valid range for an ESL plugin. Using this plugin will cause irreversible damage to your game saves."
    );

    SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::InvalidLightPlugin,
        &translate(
            "This plugin contains records that have FormIDs outside the valid range for an ESL plugin. Using this plugin will cause irreversible damage to your game saves.",
        ),
    )
}

pub(super) fn create_invalid_medium_plugin_message(plugin_name: &str) -> SourcedMessage {
    log::error!(
        "\"{plugin_name}\" contains records that have FormIDs outside the valid range for a medium plugin. Using this plugin will cause irreversible damage to your game saves."
    );

    SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::InvalidMediumPlugin,
        &translate(
            "This plugin contains records that have FormIDs outside the valid range for a medium plugin. Using this plugin will cause irreversible damage to your game saves.",
        ),
    )
}

pub(super) fn create_invalid_update_plugin_message(plugin_name: &str) -> SourcedMessage {
    log::error!(
        "\"{plugin_name}\" is an update plugin but adds new records. Using this plugin may cause irreversible damage to your game saves."
    );

    SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::InvalidUpdatePlugin,
        &translate(
            "This plugin is an update plugin but adds new records. Using this plugin may cause irreversible damage to your game saves.",
        ),
    )
}

pub(super) fn create_unsupported_light_plugin_message(
    plugin: &impl PluginInspector,
    game_id: GameId,
) -> Result<SourcedMessage, Error> {
    log::error!(
        "\"{}\" is a light plugin but the game does not support light plugins.",
        plugin.name()
    );

    if game_id == GameId::TES5VR {
        let text = if plugin.is_master() {
            // translators: {1} in this message is the name of a requirement.
            translate(
                "\"{0}\" is a light master, but {1} seems to be missing. Please ensure you have correctly installed {1} and all its requirements.",
            )
        } else {
            // translators: {1} in this message is the name of a requirement.
            translate(
                "\"{0}\" is a light plugin, but {1} seems to be missing. Please ensure you have correctly installed {1} and all its requirements.",
            )
        };

        let text = formatx!(
            text,
            escape_markdown_ascii_punctuation(plugin.name()),
            "[Skyrim VR ESL Support](https://www.nexusmods.com/skyrimspecialedition/mods/106712/)"
        )?;

        return Ok(SourcedMessage::from_formatted_text(
            MessageType::Error,
            MessageSource::LightPluginNotSupported,
            text,
        ));
    }

    if ends_with_ignore_ascii_case(plugin.name(), ".esl") {
        let text = formatx!(
            translate(
                "\"{0}\" is a .esl plugin, but the game does not support such plugins, and will not load it."
            ),
            plugin.name()
        )?;

        return Ok(SourcedMessage::from_plain_text(
            MessageType::Error,
            MessageSource::LightPluginNotSupported,
            &text,
        ));
    }

    let text = if plugin.is_master() {
        translate(
            "\"{0}\" is flagged as a light master, but the game does not support such plugins, and will load it as a full master.",
        )
    } else {
        translate(
            "\"{0}\" is flagged as a light plugin, but the game does not support such plugins, and will load it as a full plugin.",
        )
    };

    let text = formatx!(text, plugin.name())?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::LightPluginNotSupported,
        &text,
    ))
}

pub(super) fn create_unsupported_blueprint_plugin_message(plugin_name: &str) -> SourcedMessage {
    log::warn!(
        "\"{plugin_name}\" is a blueprint non-master, which is a plugin type that cannot be reliably activated, because Starfield will remove it from plugins.txt on startup."
    );

    SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::BlueprintNonMaster,
        &translate(
            "This plugin is a blueprint plugin but not a master. Blueprint non-masters are unsupported as they cannot be reliably activated.",
        ),
    )
}

pub(super) fn create_blueprint_ships_wrong_file_extension_message(
    plugin_name: &str,
) -> SourcedMessage {
    log::warn!(
        "\"{plugin_name}\" does not have the .esm file extension so cannot be implicitly activated by another plugin, and cannot be reliably explicitly activated because Starfield will remove it from plugins.txt on startup."
    );

    SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::BlueprintShipsNonEsm,
        &translate(
            "This plugin's name starts with \"BlueprintShips-\" but it does not use the \".esm\" file extension. This is unsupported as it means that this plugin cannot be reliably activated.",
        ),
    )
}

pub(super) fn create_unsupported_blueprint_ships_plugin_message(
    plugin_name: &str,
) -> SourcedMessage {
    log::warn!(
        "\"{plugin_name}\" is not a blueprint master so cannot be given a consistent load order position, because Starfield will remove it from plugins.txt on startup.",
    );

    SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::BlueprintShipsNonBlueprint,
        &translate(
            "This plugin's name starts with \"BlueprintShips-\" but it is not a blueprint plugin. This is unsupported as it means that this plugin may not be given a consistent load order position.",
        ),
    )
}

pub(super) fn create_blueprint_master_message(
    plugin_name: &str,
    master_name: &str,
) -> Result<SourcedMessage, Error> {
    log::warn!(
        "\"{plugin_name}\" is not a blueprint master and requires the blueprint master \"{master_name}\". This may cause issues in-game."
    );

    let text = formatx!(
        translate(
            "This plugin is not a blueprint master and requires the blueprint master \"{0}\". This can cause issues in-game, as this plugin will always load before \"{0}\"."
        ),
        master_name
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::BlueprintMasterMaster,
        &text,
    ))
}

pub(super) fn create_invalid_header_version_message(
    plugin_name: &str,
    header_version: f32,
    minimum_version: f32,
) -> Result<SourcedMessage, Error> {
    log::warn!(
        "\"{plugin_name}\" has a header version of {header_version}, which is less than the game's minimum supported header version of {minimum_version}."
    );

    let text = formatx!(
        translate(
            // translators: A header is the part of a file that stores data like
            //              file name and version.
            "This plugin has a header version of {0}, which is less than the game's minimum supported header version of {1}."
        ),
        header_version,
        minimum_version
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::InvalidHeaderVersion,
        &text,
    ))
}

pub(super) fn create_self_master_message(plugin_name: &str) -> SourcedMessage {
    log::error!("\"{plugin_name}\" has itself as a master.");

    SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::SelfMaster,
        &translate("This plugin has itself as a master."),
    )
}

pub(super) fn create_undefined_group_message(group_name: &str) -> Result<SourcedMessage, Error> {
    log::error!("The group \"{group_name}\" does not exist.");

    let text = formatx!(
        translate("This plugin belongs to the group \"{0}\", which does not exist."),
        group_name
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::MissingGroup,
        &text,
    ))
}

pub(super) fn create_overridden_bash_tags_message(
    plugin_name: &str,
    conflicting_tags: &[String],
) -> Result<SourcedMessage, Error> {
    let comma_separated_tags = conflicting_tags.join(", ");

    log::info!(
        "\"{plugin_name}\" has suggestions for the following Bash Tags that conflict with the plugin's BashTags file: {comma_separated_tags}."
    );

    let text = formatx!(
        translate(
            "This plugin has a BashTags file that will override the suggestions made by LOOT for the following Bash Tags: {0}."
        ),
        comma_separated_tags
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Say,
        MessageSource::BashTagsOverride,
        &text,
    ))
}

pub(super) fn create_active_full_plugins_warning(
    counts: &ActivePluginCounts,
    safe_max_active_full_plugins: u32,
) -> Result<SourcedMessage, Error> {
    log::warn!(
        "The load order has {} active full plugins, the safe limit is {}.",
        counts.full,
        safe_max_active_full_plugins
    );

    let text = if counts.light > 0 || counts.medium > 0 {
        formatx!(
            translate("You have {0} active full plugins but the game only supports up to {1}."),
            counts.full,
            safe_max_active_full_plugins
        )?
    } else {
        formatx!(
            translate("You have {0} active plugins but the game only supports up to {1}."),
            counts.full,
            safe_max_active_full_plugins
        )?
    };

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::ActivePluginsCountCheck,
        &text,
    ))
}

pub(super) fn create_mwse_active_full_plugins_warning(
    active_full_plugin_count: u32,
) -> SourcedMessage {
    log::warn!(
        "Morrowind must be launched using MWSE: {active_full_plugin_count} plugins are active, which is more than the {SAFE_MAX_ACTIVE_FULL_PLUGINS} plugins that vanilla Morrowind supports."
    );

    SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::ActivePluginsCountCheck,
        &translate(
            "Do not launch Morrowind without the use of MWSE or it will cause severe damage to your game.",
        ),
    )
}

pub(super) fn create_active_light_plugins_warning(
    game_id: GameId,
    active_light_plugin_count: u32,
) -> Result<SourcedMessage, Error> {
    log::warn!(
        "The load order has {active_light_plugin_count} active light plugins, the safe limit is {SAFE_MAX_ACTIVE_LIGHT_PLUGINS}."
    );

    let text = if game_id == GameId::Starfield {
        translate_with_plural(
            "You have {0} active small plugin but the game only supports up to {1}.",
            "You have {0} active small plugins but the game only supports up to {1}.",
            active_light_plugin_count,
        )
    } else {
        translate_with_plural(
            "You have {0} active light plugin but the game only supports up to {1}.",
            "You have {0} active light plugins but the game only supports up to {1}.",
            active_light_plugin_count,
        )
    };

    let text = formatx!(
        text,
        active_light_plugin_count,
        SAFE_MAX_ACTIVE_LIGHT_PLUGINS
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::ActivePluginsCountCheck,
        &text,
    ))
}

pub(super) fn create_light_plugin_slot_warning(
    game_id: GameId,
    counts: &ActivePluginCounts,
) -> Result<SourcedMessage, Error> {
    log::warn!(
        "{} full plugins and at least one light plugin are active at the same time.",
        counts.full
    );

    let text = if game_id == GameId::Starfield {
        translate_with_plural(
            "You have a full plugin and {0} small plugin sharing the FE load order index. Deactivate a full plugin or your small plugin to avoid potential issues.",
            "You have a full plugin and {0} small plugins sharing the FE load order index. Deactivate a full plugin or your small plugins to avoid potential issues.",
            counts.light,
        )
    } else {
        translate_with_plural(
            "You have a full plugin and {0} light plugin sharing the FE load order index. Deactivate a full plugin or your light plugin to avoid potential issues.",
            "You have a full plugin and {0} light plugins sharing the FE load order index. Deactivate a full plugin or your light plugins to avoid potential issues.",
            counts.light,
        )
    };

    let text = formatx!(text, counts.light)?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::ActivePluginsCountCheck,
        &text,
    ))
}

pub(super) fn create_active_medium_plugins_warning(
    active_medium_plugin_count: u32,
) -> Result<SourcedMessage, Error> {
    log::warn!(
        "The load order has {active_medium_plugin_count} active medium plugins, the safe limit is {SAFE_MAX_ACTIVE_MEDIUM_PLUGINS}.",
    );

    let text = formatx!(
        translate("You have {0} active medium plugins but the game only supports up to {1}."),
        active_medium_plugin_count,
        SAFE_MAX_ACTIVE_MEDIUM_PLUGINS
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::ActivePluginsCountCheck,
        &text,
    ))
}

pub(super) fn create_medium_plugin_slot_warning(active_full_plugin_count: u32) -> SourcedMessage {
    log::warn!(
        "{active_full_plugin_count} full plugins and at least one medium plugin are active at the same time.",
    );

    SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::ActivePluginsCountCheck,
        &translate(
            "You have a full plugin and at least one medium plugin sharing the FD load order index. Deactivate a full plugin or all your medium plugins to avoid potential issues.",
        ),
    )
}

pub(super) fn create_case_sensitive_game_path_warning(
    game_name: &str,
) -> Result<SourcedMessage, Error> {
    let text = formatx!(
        translate(
            // translators: The placeholder is for the current game's name.
            "{0} is installed in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows."
        ),
        game_name
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::CaseSensitivePathCheck,
        &text,
    ))
}

pub(super) fn create_case_sensitive_game_local_path_warning(
    game_name: &str,
) -> Result<SourcedMessage, Error> {
    let text = formatx!(
        translate(
            // translators: The placeholder is for the current game's name.
            "{0}'s local application data is stored in a case-sensitive location. This may cause issues as the game, mods and LOOT may assume that filesystem paths are not case-sensitive, which is the default on Windows."
        ),
        game_name
    )?;

    Ok(SourcedMessage::from_plain_text(
        MessageType::Warn,
        MessageSource::CaseSensitivePathCheck,
        &text,
    ))
}

pub(super) fn create_dirty_edits_warning(
    cleaning_data: &PluginCleaningData,
    language: &str,
) -> Result<SourcedMessage, Error> {
    let utility = cleaning_data.cleaning_utility();
    let itm_c = cleaning_data.itm_count();
    let ref_c = cleaning_data.deleted_reference_count();
    let nav_c = cleaning_data.deleted_navmesh_count();

    // Gettext doesn't support plural forms for sentences containing multiple
    // different plurals, so concatenating these is the best that can be done
    // for most forms of dirty edits message.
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
        formatx!(
            translate_with_plural(
                "{0} found {1} ITM record.",
                "{0} found {1} ITM records.",
                itm_c
            ),
            utility,
            itm_c
        )?
    } else if ref_c > 0 {
        formatx!(
            translate_with_plural(
                "{0} found {1} deleted reference.",
                "{0} found {1} deleted references.",
                ref_c
            ),
            utility,
            ref_c
        )?
    } else {
        formatx!(
            translate_with_plural(
                "{0} found {1} deleted navmesh.",
                "{0} found {1} deleted navmeshes.",
                nav_c
            ),
            utility,
            nav_c
        )?
    };

    if let Some(detail) = select_message_content(cleaning_data.detail(), language) {
        text.push(' ');
        text.push_str(detail.text());
    }

    Ok(SourcedMessage::from_formatted_text(
        MessageType::Warn,
        MessageSource::CleaningMetadata,
        text,
    ))
}

#[cfg(test)]
mod tests {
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
