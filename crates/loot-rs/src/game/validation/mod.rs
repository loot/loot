mod bash_tags;
mod messages;

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use libloot::Plugin;
use libloot::metadata::{File, MessageType, PluginMetadata, Tag};

use crate::Error;
use crate::game::{GameId, has_plugin_file_extension};
use crate::gettext::translate_with_plural;
use crate::sourced_message::SourcedMessage;
use crate::str::{ends_with_ignore_ascii_case, starts_with_ignore_ascii_case};

use self::messages::{
    MWSE_SAFE_MAX_ACTIVE_FULL_PLUGINS, SAFE_MAX_ACTIVE_FULL_PLUGINS, SAFE_MAX_ACTIVE_LIGHT_PLUGINS,
    SAFE_MAX_ACTIVE_MEDIUM_PLUGINS, create_active_full_plugins_warning,
    create_active_light_plugins_warning, create_active_medium_plugins_warning,
    create_blueprint_master_message, create_blueprint_ships_wrong_file_extension_message,
    create_case_sensitive_game_local_path_warning, create_case_sensitive_game_path_warning,
    create_inactive_master_message, create_invalid_header_version_message,
    create_invalid_light_plugin_message, create_invalid_medium_plugin_message,
    create_invalid_update_plugin_message, create_light_master_with_non_master_master_message,
    create_light_plugin_slot_warning, create_medium_plugin_slot_warning,
    create_missing_master_message, create_missing_requirement_message,
    create_mwse_active_full_plugins_warning, create_overridden_bash_tags_message,
    create_present_incompatibility_message, create_self_master_message,
    create_undefined_group_message, create_unsupported_blueprint_plugin_message,
    create_unsupported_blueprint_ships_plugin_message, create_unsupported_light_plugin_message,
};

pub use bash_tags::{get_tag_conflicts, read_bash_tags_file};
pub use messages::create_dirty_edits_warning;

// OpenMW can theoretically support up to i32::MAX - 1 active plugins.
#[derive(Default)]
pub(crate) struct ActivePluginCounts {
    pub full: u32,
    pub light: u32,
    pub medium: u32,
}

pub(super) trait GameInspector {
    fn is_plugin_active(&self, plugin_name: &str) -> bool;

    fn file_exists(&self, file_name: &str) -> bool;

    fn evaluate_constraint(&self, constraint: &str) -> Result<bool, Error>;

    fn supports_light_plugins(&self) -> bool;

    fn game_id(&self) -> GameId;

    fn minimum_header_version(&self) -> f32;

    fn is_group_defined(&self, group_name: &str) -> bool;

    fn read_bash_tags_file(&self, plugin_name: &str) -> Result<Vec<Tag>, Error>;

    fn get_plugin(&self, plugin_name: &str) -> Option<impl PluginInspector>;
}

pub(super) trait PluginInspector {
    fn name(&self) -> &str;

    fn masters(&self) -> Result<Vec<String>, Error>;

    fn bash_tags(&self) -> &[String];

    fn is_master(&self) -> bool;

    fn is_light_plugin(&self) -> bool;

    fn is_valid_as_light_plugin(&self) -> Result<bool, Error>;

    fn is_medium_plugin(&self) -> bool;

    fn is_valid_as_medium_plugin(&self) -> Result<bool, Error>;

    fn is_update_plugin(&self) -> bool;

    fn is_valid_as_update_plugin(&self) -> Result<bool, Error>;

    fn is_blueprint_plugin(&self) -> bool;

    fn header_version(&self) -> Option<f32>;
}

impl PluginInspector for Plugin {
    fn name(&self) -> &str {
        Plugin::name(self)
    }

    fn masters(&self) -> Result<Vec<String>, Error> {
        Ok(Plugin::masters(self)?)
    }

    fn bash_tags(&self) -> &[String] {
        Plugin::bash_tags(self)
    }

    fn is_master(&self) -> bool {
        Plugin::is_master(self)
    }

    fn is_light_plugin(&self) -> bool {
        Plugin::is_light_plugin(self)
    }

    fn is_valid_as_light_plugin(&self) -> Result<bool, Error> {
        Ok(Plugin::is_valid_as_light_plugin(self)?)
    }

    fn is_medium_plugin(&self) -> bool {
        Plugin::is_medium_plugin(self)
    }

    fn is_valid_as_medium_plugin(&self) -> Result<bool, Error> {
        Ok(Plugin::is_valid_as_medium_plugin(self)?)
    }

    fn is_update_plugin(&self) -> bool {
        Plugin::is_update_plugin(self)
    }

    fn is_valid_as_update_plugin(&self) -> Result<bool, Error> {
        Ok(Plugin::is_valid_as_update_plugin(self)?)
    }

    fn is_blueprint_plugin(&self) -> bool {
        Plugin::is_blueprint_plugin(self)
    }

    fn header_version(&self) -> Option<f32> {
        Plugin::header_version(self)
    }
}

impl<T: PluginInspector> PluginInspector for Arc<T> {
    fn name(&self) -> &str {
        T::name(self)
    }

    fn masters(&self) -> Result<Vec<String>, Error> {
        T::masters(self)
    }

    fn bash_tags(&self) -> &[String] {
        T::bash_tags(self)
    }

    fn is_master(&self) -> bool {
        T::is_master(self)
    }

    fn is_light_plugin(&self) -> bool {
        T::is_light_plugin(self)
    }

    fn is_valid_as_light_plugin(&self) -> Result<bool, Error> {
        T::is_valid_as_light_plugin(self)
    }

    fn is_medium_plugin(&self) -> bool {
        T::is_medium_plugin(self)
    }

    fn is_valid_as_medium_plugin(&self) -> Result<bool, Error> {
        T::is_valid_as_medium_plugin(self)
    }

    fn is_update_plugin(&self) -> bool {
        T::is_update_plugin(self)
    }

    fn is_valid_as_update_plugin(&self) -> Result<bool, Error> {
        T::is_valid_as_update_plugin(self)
    }

    fn is_blueprint_plugin(&self) -> bool {
        T::is_blueprint_plugin(self)
    }

    fn header_version(&self) -> Option<f32> {
        T::header_version(self)
    }
}

pub(super) fn check_install_validity(
    game: &impl GameInspector,
    plugin: &impl PluginInspector,
    metadata: &PluginMetadata,
    language: &str,
) -> Result<Vec<SourcedMessage>, Error> {
    log::trace!(
        "Check that the current install is valid according to {}'s data",
        plugin.name()
    );

    let mut messages = Vec::new();

    if game.is_plugin_active(plugin.name()) {
        validate_files(
            &mut messages,
            plugin.name(),
            metadata.requirements(),
            language,
            |file| {
                if !game.file_exists(file.name().as_str()) {
                    Ok(true)
                } else if let Some(constraint) = file.constraint() {
                    game.evaluate_constraint(constraint).map(|b| !b)
                } else {
                    Ok(false)
                }
            },
            create_missing_requirement_message,
        )?;

        validate_files(
            &mut messages,
            plugin.name(),
            metadata.incompatibilities(),
            language,
            |file| {
                Ok(game.file_exists(file.name().as_str())
                    && (!has_plugin_file_extension(game.game_id(), file.name().as_str())
                        || game.is_plugin_active(file.name().as_str())))
            },
            create_present_incompatibility_message,
        )?;
    }

    validate_masters(&mut messages, game, plugin, metadata)?;

    if plugin.is_light_plugin() && !plugin.is_valid_as_light_plugin()? {
        messages.push(create_invalid_light_plugin_message(plugin.name()));
    }

    if plugin.is_medium_plugin() & !plugin.is_valid_as_medium_plugin()? {
        messages.push(create_invalid_medium_plugin_message(plugin.name()));
    }

    if plugin.is_update_plugin() && !plugin.is_valid_as_update_plugin()? {
        messages.push(create_invalid_update_plugin_message(plugin.name()));
    }

    if !game.supports_light_plugins() && plugin.is_light_plugin() {
        messages.push(create_unsupported_light_plugin_message(
            plugin,
            game.game_id(),
        )?);
    }

    if plugin.is_blueprint_plugin() && !plugin.is_master() {
        messages.push(create_unsupported_blueprint_plugin_message(plugin.name()));
    }

    if game.game_id() == GameId::Starfield
        && starts_with_ignore_ascii_case(plugin.name(), "BlueprintShips-")
    {
        if !ends_with_ignore_ascii_case(plugin.name(), ".esm") {
            messages.push(create_blueprint_ships_wrong_file_extension_message(
                plugin.name(),
            ));
        }

        if !plugin.is_blueprint_plugin() {
            messages.push(create_unsupported_blueprint_ships_plugin_message(
                plugin.name(),
            ));
        }
    }

    if let Some(v) = plugin.header_version()
        && v < game.minimum_header_version()
    {
        messages.push(create_invalid_header_version_message(
            plugin.name(),
            v,
            game.minimum_header_version(),
        )?);
    }

    if let Some(group) = metadata.group()
        && !game.is_group_defined(group)
    {
        messages.push(create_undefined_group_message(group)?);
    }

    if !metadata.tags().is_empty() {
        let bash_tags_file_tags = game.read_bash_tags_file(plugin.name())?;
        let conflicting_tags = get_tag_conflicts(metadata.tags(), &bash_tags_file_tags);

        if !conflicting_tags.is_empty() {
            messages.push(create_overridden_bash_tags_message(
                plugin.name(),
                &conflicting_tags,
            )?);
        }
    }

    // Also generate dirty messages.
    for cleaning_data in metadata.dirty_info() {
        messages.push(create_dirty_edits_warning(cleaning_data, language)?);
    }

    Ok(messages)
}

pub(super) fn validate_active_plugin_counts(
    messages: &mut Vec<SourcedMessage>,
    game_id: GameId,
    counts: &ActivePluginCounts,
    is_mwse_installed: bool,
) -> Result<(), Error> {
    let safe_max_active_full_plugins = get_safe_max_active_full_plugins(game_id, is_mwse_installed);

    if counts.full > safe_max_active_full_plugins {
        messages.push(create_active_full_plugins_warning(
            counts,
            safe_max_active_full_plugins,
        )?);
    }

    if is_mwse_installed
        && counts.full > SAFE_MAX_ACTIVE_FULL_PLUGINS
        && counts.full <= MWSE_SAFE_MAX_ACTIVE_FULL_PLUGINS
    {
        messages.push(create_mwse_active_full_plugins_warning(counts.full));
    }

    // TODO: Replace these sentence fragments with complete sentences.
    let light_plugin_text = if game_id == GameId::Starfield {
        translate_with_plural("small plugin", "small plugins", counts.light)
    } else {
        translate_with_plural("light plugin", "light plugins", counts.light)
    };

    if counts.light > SAFE_MAX_ACTIVE_LIGHT_PLUGINS {
        messages.push(create_active_light_plugins_warning(
            counts.light,
            &light_plugin_text,
        )?);
    }

    if counts.full >= SAFE_MAX_ACTIVE_FULL_PLUGINS && counts.light > 0 {
        messages.push(create_light_plugin_slot_warning(
            counts,
            &light_plugin_text,
        )?);
    }

    if counts.medium > SAFE_MAX_ACTIVE_MEDIUM_PLUGINS {
        messages.push(create_active_medium_plugins_warning(counts.medium)?);
    }

    if counts.full >= (SAFE_MAX_ACTIVE_FULL_PLUGINS - 1) && counts.medium > 0 {
        messages.push(create_medium_plugin_slot_warning(counts.full));
    }

    Ok(())
}

pub(super) fn validate_game_paths(
    messages: &mut Vec<SourcedMessage>,
    game_name: &str,
    data_path: &Path,
    game_local_path: Option<&Path>,
    warn_on_case_sensitive_paths: bool,
) -> Result<(), Error> {
    if let Ok(true) = is_path_case_sensitive(data_path) {
        log::warn!(
            "The game data path {} is case-sensitive, which may cause issues as case-insensitivity is assumed.",
            data_path.display()
        );

        if warn_on_case_sensitive_paths {
            messages.push(create_case_sensitive_game_path_warning(game_name)?);
        }
    }

    if let Some(game_local_path) = game_local_path {
        if !game_local_path.exists() {
            // The directory does not exist. It might be because the parent
            // directory is case-sensitive and LOOT's configuration uses the
            // wrong case, or it might just be because the directory has not yet
            // been created. create the directory as doing so is usually
            // harmless either way, and means we can then check its
            // case-sensitivity.
            log::warn!(
                "The game's configured local data path cannot be found, creating it so that it can be checked for case-sensitivity."
            );
            std::fs::create_dir_all(game_local_path)?;
        }

        if let Ok(true) = is_path_case_sensitive(game_local_path) {
            log::warn!(
                "The game local path {} is case-sensitive, which may cause issues as case-insensitivity is assumed.",
                data_path.display()
            );

            if warn_on_case_sensitive_paths {
                messages.push(create_case_sensitive_game_local_path_warning(game_name)?);
            }
        }
    } else {
        log::debug!(
            "The game's configured local data path is empty, so the path cannot be checked for case-sensitivity."
        );
    }

    Ok(())
}

fn validate_files(
    messages: &mut Vec<SourcedMessage>,
    plugin_name: &str,
    files: &[File],
    language: &str,
    is_invalid: impl Fn(&File) -> Result<bool, Error>,
    create_message: impl Fn(&str, &File, &str) -> Result<(SourcedMessage, String), Error>,
) -> Result<(), Error> {
    let mut names_with_messages = HashSet::new();

    for file in files {
        if is_invalid(file)? {
            let (message, name_used) = create_message(plugin_name, file, language)?;

            if names_with_messages.contains(&name_used) {
                continue;
            }

            messages.push(message);
            names_with_messages.insert(name_used);
        }
    }

    Ok(())
}

fn contains_filter_tag(tags: &[Tag]) -> bool {
    tags.iter().any(|tag| tag.name() == "Filter")
}

fn contains_filter_tag_name(tags: &[String]) -> bool {
    tags.iter().any(|tag| tag == "Filter")
}

fn validate_masters(
    messages: &mut Vec<SourcedMessage>,
    game: &impl GameInspector,
    plugin: &impl PluginInspector,
    metadata: &PluginMetadata,
) -> Result<(), Error> {
    let expect_active_masters = game.is_plugin_active(plugin.name())
        && !(contains_filter_tag_name(plugin.bash_tags()) || contains_filter_tag(metadata.tags()));

    let expect_installed_masters = matches!(
        game.game_id(),
        GameId::TES3 | GameId::OpenMW | GameId::Starfield
    );

    let is_light_master =
        plugin.is_light_plugin() && !ends_with_ignore_ascii_case(plugin.name(), ".esp");

    let check_for_non_blueprint_masters =
        game.game_id() == GameId::Starfield && !plugin.is_blueprint_plugin();

    for master_name in plugin.masters()? {
        if (expect_active_masters || expect_installed_masters) && !game.file_exists(&master_name) {
            let message_type = if expect_active_masters {
                MessageType::Error
            } else {
                MessageType::Warn
            };
            messages.push(create_missing_master_message(
                plugin.name(),
                &master_name,
                message_type,
            )?);
        } else if expect_active_masters && !game.is_plugin_active(&master_name) {
            messages.push(create_inactive_master_message(plugin.name(), &master_name)?);
        }

        if unicase::eq(plugin.name(), &master_name) {
            messages.push(create_self_master_message(plugin.name()));
        }

        if !is_light_master && !check_for_non_blueprint_masters {
            continue;
        }

        let Some(master) = game.get_plugin(&master_name) else {
            log::debug!(
                "Tried to get plugin object for master \"{}\" of \"{}\" but it was not loaded.",
                master_name,
                plugin.name()
            );
            continue;
        };

        if is_light_master && !master.is_light_plugin() && !master.is_master() {
            messages.push(create_light_master_with_non_master_master_message(
                plugin.name(),
                &master_name,
                game.game_id(),
            )?);
        }

        if check_for_non_blueprint_masters && master.is_blueprint_plugin() && master.is_master() {
            messages.push(create_blueprint_master_message(
                plugin.name(),
                &master_name,
            )?);
        }
    }

    Ok(())
}

fn get_safe_max_active_full_plugins(game_id: GameId, is_mwse_installed: bool) -> u32 {
    const OPENMW_SAFE_MAX_ACTIVE_FULL_PLUGINS: u32 = 0x7FFF_FFFE;

    if game_id == GameId::OpenMW {
        OPENMW_SAFE_MAX_ACTIVE_FULL_PLUGINS
    } else if is_mwse_installed {
        log::info!(
            "MWSE is installed, which raises the safe maximum number of active plugins from {SAFE_MAX_ACTIVE_FULL_PLUGINS} to {MWSE_SAFE_MAX_ACTIVE_FULL_PLUGINS}"
        );

        MWSE_SAFE_MAX_ACTIVE_FULL_PLUGINS
    } else {
        SAFE_MAX_ACTIVE_FULL_PLUGINS
    }
}

fn is_path_case_sensitive(path: &Path) -> Result<bool, ()> {
    let Some(filename) = path.file_name().and_then(|name| name.to_str()) else {
        log::error!(
            "Cannot check if path \"{}\" is case sensitive because it has no filename",
            path.display()
        );
        return Err(());
    };

    let parent_path = path.parent().unwrap_or_else(|| Path::new(""));
    let lowercased = parent_path.join(filename.to_lowercase());
    let uppercased = parent_path.join(filename.to_uppercase());

    match (
        std::fs::canonicalize(lowercased),
        std::fs::canonicalize(uppercased),
    ) {
        (Ok(lowercased), Ok(uppercased)) => Ok(lowercased != uppercased),
        _ => Ok(true),
    }
}
