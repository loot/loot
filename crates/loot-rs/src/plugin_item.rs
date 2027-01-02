use std::sync::Arc;

use formatx::formatx;
use libloot::Plugin;
use libloot::metadata::{Location, MessageType, PluginMetadata};
use rayon::prelude::*;

use crate::game::ActivePluginCounts;
use crate::sourced_message::to_sourced_messages;
use crate::{Error, Game, GameId, MessageSource, SourcedMessage, translate};

#[derive(Debug, PartialEq)]
#[expect(clippy::struct_excessive_bools)]
pub struct PluginItem {
    pub game_id: GameId,
    pub name: String,
    pub load_order_index: Option<u32>,
    pub crc: Option<u32>,
    pub version: Option<String>,
    pub group: Option<String>,
    pub cleaning_utility: Option<String>,

    pub is_active: bool,
    pub is_dirty: bool,
    pub is_empty: bool,
    pub is_master: bool,
    pub is_blueprint_master: bool,
    pub is_light_plugin: bool,
    pub is_medium_plugin: bool,
    pub loads_archive: bool,
    pub has_user_metadata: bool,
    pub is_creation_club_plugin: bool,
    pub has_load_after_metadata: bool,
    pub has_load_after_user_metadata: bool,
    pub has_load_order_metadata: bool,

    pub current_tags: Vec<String>,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,

    pub messages: Vec<SourcedMessage>,
    pub locations: Vec<Location>,
}

impl PluginItem {
    pub(crate) fn new(
        game_id: GameId,
        plugin: &Plugin,
        game: &Game,
        load_order_index: Option<u32>,
        is_active: bool,
        language: &str,
    ) -> Result<Self, Error> {
        Self::new_with_inspectors(game_id, plugin, game, load_order_index, is_active, language)
    }

    fn new_with_inspectors<P: PluginInspector>(
        game_id: GameId,
        plugin: &P,
        game: &impl GameInspector<P>,
        load_order_index: Option<u32>,
        is_active: bool,
        language: &str,
    ) -> Result<Self, Error> {
        let name = plugin.name();

        let user_metadata = game.user_metadata(name, false)?;
        let has_user_metadata = user_metadata
            .as_ref()
            .is_some_and(|metadata| !metadata.has_name_only());
        let has_load_after_user_metadata = user_metadata
            .as_ref()
            .is_some_and(|metadata| !metadata.load_after_files().is_empty());

        let (evaluated_metadata, mut messages) = evaluate_metadata(game, name)?;

        let has_load_after_metadata = !evaluated_metadata.load_after_files().is_empty();
        let has_load_order_metadata = has_load_after_metadata
            || !evaluated_metadata.requirements().is_empty()
            || evaluated_metadata.group().is_some();

        messages.extend(to_sourced_messages(
            evaluated_metadata.messages(),
            MessageSource::MessageMetadata,
            language,
        ));
        messages.extend(game.check_install_validity(name, &evaluated_metadata, language)?);

        let add_tags: Vec<_> = evaluated_metadata
            .tags()
            .iter()
            .filter(|t| t.is_addition())
            .map(|t| t.name().to_owned())
            .collect();
        let remove_tags: Vec<_> = evaluated_metadata
            .tags()
            .iter()
            .filter(|t| !t.is_addition())
            .map(|t| t.name().to_owned())
            .collect();

        let mut locations = evaluated_metadata.locations().to_vec();

        // Set numbered names for locations with no existing name so that URLs
        // don't appear in the UI.
        if let [location] = locations.as_mut_slice()
            && location.name().is_none_or(str::is_empty)
        {
            *location = Location::new(location.url().to_owned()).with_name(translate("Location"));
        } else if locations.len() > 1 {
            for (index, location) in locations.iter_mut().enumerate() {
                if location.name().is_none_or(str::is_empty) {
                    let location_name = formatx!(translate("Location {0}"), index + 1)?;
                    *location = Location::new(location.url().to_owned()).with_name(location_name);
                }
            }
        }

        Ok(Self {
            game_id,
            name: name.to_owned(),
            load_order_index,
            crc: plugin.crc(),
            version: plugin.version().map(str::to_owned),
            group: evaluated_metadata.group().map(str::to_owned),
            cleaning_utility: evaluated_metadata
                .clean_info()
                .first()
                .map(|c| c.cleaning_utility().to_owned()),

            is_active,
            is_dirty: !evaluated_metadata.dirty_info().is_empty(),
            is_empty: plugin.is_empty(),
            is_master: plugin.is_master(),
            is_blueprint_master: plugin.is_master() && plugin.is_blueprint_plugin(),
            is_light_plugin: plugin.is_light_plugin(),
            is_medium_plugin: plugin.is_medium_plugin(),
            loads_archive: plugin.loads_archive(),
            has_user_metadata,
            is_creation_club_plugin: game.is_creation_club_plugin(name),
            has_load_after_metadata,
            has_load_after_user_metadata,
            has_load_order_metadata,

            current_tags: plugin.bash_tags().to_vec(),
            add_tags,
            remove_tags,

            messages,
            locations,
        })
    }
}

pub(crate) fn get_plugin_items<T: AsRef<str>>(
    plugin_names: &[T],
    game: &Game,
    language: &str,
) -> Result<Vec<PluginItem>, Error> {
    map_from_load_order_data(plugin_names, game, |plugin, load_order_index, is_active| {
        PluginItem::new_with_inspectors(
            game.game_id(),
            plugin,
            game,
            load_order_index,
            is_active,
            language,
        )
    })
}

pub(crate) fn map_from_load_order_data<T, I, F, P>(
    plugin_names: &[T],
    game: &impl GameInspector<P>,
    mapper: F,
) -> Result<Vec<I>, Error>
where
    T: AsRef<str>,
    I: Send,
    F: for<'a> Fn(&'a P, Option<u32>, bool) -> Result<I, Error> + Sync,
    P: PluginInspector + Send + Sync,
{
    let mut plugin_data = Vec::with_capacity(plugin_names.len());

    let mut counts = ActivePluginCounts::default();
    for plugin_name in plugin_names {
        let Some(plugin) = game.plugin(plugin_name.as_ref()) else {
            log::warn!(
                "The plugin \"{}\" appears in the given load order but is not loaded",
                plugin_name.as_ref()
            );
            continue;
        };

        let is_active = game.is_plugin_active(plugin_name.as_ref());

        let load_order_index = if is_active {
            if plugin.is_light_plugin() {
                let index = Some(counts.light);
                counts.light += 1;
                index
            } else if plugin.is_medium_plugin() {
                let index = Some(counts.medium);
                counts.medium += 1;
                index
            } else {
                let index = Some(counts.full);
                counts.full += 1;
                index
            }
        } else {
            None
        };

        plugin_data.push((plugin, load_order_index, is_active));
    }

    let result: Result<Vec<I>, String> = plugin_data
        .into_par_iter()
        .map(|(plugin, load_order_index, is_active)| {
            mapper(plugin.as_ref(), load_order_index, is_active).map_err(|e| e.to_string())
        })
        .collect();

    result.map_err(Into::into)
}

fn evaluate_metadata<P>(
    game: &impl GameInspector<P>,
    plugin_name: &str,
) -> Result<(PluginMetadata, Vec<SourcedMessage>), Error>
where
    P: PluginInspector,
{
    let mut evaluation_errors = Vec::new();

    let evaluated_masterlist_metadata = match game.masterlist_metadata(plugin_name, true) {
        Ok(m) => m,
        Err(e) => {
            log::error!(
                "\"{plugin_name}\"'s masterlist metadata contains a condition that could not be evaluated. Details: {e}"
            );
            evaluation_errors.push(create_eval_failed_message(plugin_name, &e)?);
            None
        }
    };

    let evaluated_user_metadata = match game.user_metadata(plugin_name, true) {
        Ok(m) => m,
        Err(e) => {
            log::error!(
                "\"{plugin_name}\"'s user metadata contains a condition that could not be evaluated. Details: {e}"
            );
            evaluation_errors.push(create_eval_failed_message(plugin_name, &e)?);
            None
        }
    };

    let mut metadata = PluginMetadata::new(plugin_name)?;
    if let Some(user_metadata) = evaluated_user_metadata {
        metadata = user_metadata;
    }

    if let Some(masterlist_metadata) = evaluated_masterlist_metadata {
        metadata.merge_metadata(&masterlist_metadata);
    }

    Ok((metadata, evaluation_errors))
}

fn create_eval_failed_message(plugin_name: &str, error: &Error) -> Result<SourcedMessage, Error> {
    // This error message contains untranslatable descriptive text. It's
    // probably still better to include it than to leave it in the log, since
    // it may be due to a user-provided condition string.
    let text = formatx!(
        translate("\"{0}\" contains a condition that could not be evaluated. Details: {1}"),
        plugin_name,
        error
    )?;
    Ok(SourcedMessage::from_plain_text(
        MessageType::Error,
        MessageSource::ConditionEvalFailed,
        &text,
    ))
}

pub(crate) trait GameInspector<P: PluginInspector> {
    fn game_id(&self) -> GameId;

    fn plugin(&self, plugin_name: &str) -> Option<Arc<P>>;

    fn is_plugin_active(&self, plugin_name: &str) -> bool;

    fn is_creation_club_plugin(&self, plugin_name: &str) -> bool;

    fn user_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Option<PluginMetadata>, Error>;

    fn masterlist_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Option<PluginMetadata>, Error>;

    fn check_install_validity(
        &self,
        plugin_name: &str,
        metadata: &PluginMetadata,
        language: &str,
    ) -> Result<Vec<SourcedMessage>, Error>;
}

impl GameInspector<Plugin> for Game {
    fn game_id(&self) -> GameId {
        self.settings().id()
    }

    fn plugin(&self, plugin_name: &str) -> Option<Arc<Plugin>> {
        Game::plugin(self, plugin_name)
    }

    fn is_plugin_active(&self, plugin_name: &str) -> bool {
        Game::is_plugin_active(self, plugin_name)
    }

    fn is_creation_club_plugin(&self, plugin_name: &str) -> bool {
        Game::is_creation_club_plugin(self, plugin_name.to_owned())
    }

    fn user_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Option<PluginMetadata>, Error> {
        Game::user_metadata(self, plugin_name, evaluate_conditions)
    }

    fn masterlist_metadata(
        &self,
        plugin_name: &str,
        evaluate_conditions: bool,
    ) -> Result<Option<PluginMetadata>, Error> {
        Game::masterlist_metadata(self, plugin_name, evaluate_conditions)
    }

    fn check_install_validity(
        &self,
        plugin_name: &str,
        metadata: &PluginMetadata,
        language: &str,
    ) -> Result<Vec<SourcedMessage>, Error> {
        let plugin = self
            .plugin(plugin_name)
            .ok_or_else(|| format!("Plugin \"{plugin_name}\" is not loaded"))?;
        Game::check_install_validity(self, plugin.as_ref(), metadata, language)
    }
}

pub(crate) trait PluginInspector {
    fn name(&self) -> &str;

    fn crc(&self) -> Option<u32>;

    fn version(&self) -> Option<&str>;

    fn is_empty(&self) -> bool;

    fn is_master(&self) -> bool;

    fn is_blueprint_plugin(&self) -> bool;

    fn is_light_plugin(&self) -> bool;

    fn is_medium_plugin(&self) -> bool;

    fn loads_archive(&self) -> bool;

    fn bash_tags(&self) -> &[String];
}

impl PluginInspector for Plugin {
    fn name(&self) -> &str {
        Plugin::name(self)
    }

    fn crc(&self) -> Option<u32> {
        Plugin::crc(self)
    }

    fn version(&self) -> Option<&str> {
        Plugin::version(self)
    }

    fn is_empty(&self) -> bool {
        Plugin::is_empty(self)
    }

    fn is_master(&self) -> bool {
        Plugin::is_master(self)
    }

    fn is_blueprint_plugin(&self) -> bool {
        Plugin::is_blueprint_plugin(self)
    }

    fn is_light_plugin(&self) -> bool {
        Plugin::is_light_plugin(self)
    }

    fn is_medium_plugin(&self) -> bool {
        Plugin::is_medium_plugin(self)
    }

    fn loads_archive(&self) -> bool {
        Plugin::loads_archive(self)
    }

    fn bash_tags(&self) -> &[String] {
        Plugin::bash_tags(self)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use libloot::metadata::{PluginCleaningData, Tag, TagSuggestion};

    use super::*;

    #[expect(
        clippy::struct_excessive_bools,
        reason = "The fixture sets each plugin property independently"
    )]
    struct MockPlugin {
        name: String,
        crc: Option<u32>,
        version: Option<String>,
        is_empty: bool,
        is_master: bool,
        is_blueprint_plugin: bool,
        is_light_plugin: bool,
        is_medium_plugin: bool,
        loads_archive: bool,
        bash_tags: Vec<String>,
    }

    impl PluginInspector for MockPlugin {
        fn name(&self) -> &str {
            &self.name
        }

        fn crc(&self) -> Option<u32> {
            self.crc
        }

        fn version(&self) -> Option<&str> {
            self.version.as_deref()
        }

        fn is_empty(&self) -> bool {
            self.is_empty
        }

        fn is_master(&self) -> bool {
            self.is_master
        }

        fn is_blueprint_plugin(&self) -> bool {
            self.is_blueprint_plugin
        }

        fn is_light_plugin(&self) -> bool {
            self.is_light_plugin
        }

        fn is_medium_plugin(&self) -> bool {
            self.is_medium_plugin
        }

        fn loads_archive(&self) -> bool {
            self.loads_archive
        }

        fn bash_tags(&self) -> &[String] {
            &self.bash_tags
        }
    }

    #[derive(Default)]
    struct MockGame {
        plugins: HashMap<String, Arc<MockPlugin>>,
        active_plugins: HashSet<String>,
        user_metadata: Option<PluginMetadata>,
        masterlist_metadata: Option<PluginMetadata>,
        fail_user_metadata_evaluation: bool,
        fail_masterlist_metadata_evaluation: bool,
        is_creation_club_plugin: bool,
        validity_messages: Vec<SourcedMessage>,
    }

    impl GameInspector<MockPlugin> for MockGame {
        fn game_id(&self) -> GameId {
            GameId::TES5
        }

        fn plugin(&self, plugin_name: &str) -> Option<Arc<MockPlugin>> {
            Some(Arc::clone(self.plugins.get(plugin_name)?))
        }

        fn is_plugin_active(&self, plugin_name: &str) -> bool {
            self.active_plugins.contains(plugin_name)
        }

        fn is_creation_club_plugin(&self, _plugin_name: &str) -> bool {
            self.is_creation_club_plugin
        }

        fn user_metadata(
            &self,
            _plugin_name: &str,
            evaluate_conditions: bool,
        ) -> Result<Option<PluginMetadata>, Error> {
            if evaluate_conditions && self.fail_user_metadata_evaluation {
                return Err("user condition evaluation failed".into());
            }
            Ok(self.user_metadata.clone())
        }

        fn masterlist_metadata(
            &self,
            _plugin_name: &str,
            evaluate_conditions: bool,
        ) -> Result<Option<PluginMetadata>, Error> {
            if evaluate_conditions && self.fail_masterlist_metadata_evaluation {
                return Err("masterlist condition evaluation failed".into());
            }
            Ok(self.masterlist_metadata.clone())
        }

        fn check_install_validity(
            &self,
            _plugin_name: &str,
            _metadata: &PluginMetadata,
            _language: &str,
        ) -> Result<Vec<SourcedMessage>, Error> {
            Ok(self.validity_messages.clone())
        }
    }

    fn plugin() -> MockPlugin {
        MockPlugin {
            name: "test.esp".to_owned(),
            crc: Some(123),
            version: Some("1.2.3".to_owned()),
            is_empty: true,
            is_master: true,
            is_blueprint_plugin: true,
            is_light_plugin: true,
            is_medium_plugin: false,
            loads_archive: true,
            bash_tags: vec!["CurrentTag".to_owned()],
        }
    }

    mod plugin_item {
        use super::*;

        mod new_with_inspectors {
            use super::*;

            #[test]
            fn should_populate_fields_from_plugin_and_merged_metadata() {
                let mut user_metadata = PluginMetadata::new("test.esp").unwrap();
                user_metadata.set_group("group1".to_owned());
                user_metadata.set_tags(vec![Tag::new(
                    "C.Climate".to_owned(),
                    TagSuggestion::Removal,
                )]);
                user_metadata.set_locations(vec![
                    Location::new("https://example.com/one".to_owned()),
                    Location::new("https://example.com/two".to_owned())
                        .with_name("Named".to_owned()),
                ]);
                user_metadata
                    .set_dirty_info(vec![PluginCleaningData::new(123, "utility1".to_owned())]);
                user_metadata
                    .set_clean_info(vec![PluginCleaningData::new(456, "utility2".to_owned())]);

                let mut masterlist_metadata = PluginMetadata::new("test.esp").unwrap();
                masterlist_metadata.set_group("group2".to_owned());
                masterlist_metadata
                    .set_tags(vec![Tag::new("Relev".to_owned(), TagSuggestion::Addition)]);

                let game = MockGame {
                    user_metadata: Some(user_metadata),
                    masterlist_metadata: Some(masterlist_metadata),
                    is_creation_club_plugin: true,
                    ..MockGame::default()
                };
                let plugin = plugin();

                let item = PluginItem::new_with_inspectors(
                    GameId::TES5SE,
                    &plugin,
                    &game,
                    Some(7),
                    true,
                    "en",
                )
                .unwrap();

                assert_eq!(GameId::TES5SE, item.game_id);
                assert_eq!("test.esp", item.name);
                assert_eq!(Some(7), item.load_order_index);
                assert_eq!(Some(123), item.crc);
                assert_eq!(Some("1.2.3".to_owned()), item.version);
                assert_eq!(Some("group1".to_owned()), item.group);
                assert_eq!(Some("utility2".to_owned()), item.cleaning_utility);
                assert!(item.is_active);
                assert!(item.is_dirty);
                assert!(item.is_empty);
                assert!(item.is_master);
                assert!(item.is_blueprint_master);
                assert!(item.is_light_plugin);
                assert!(!item.is_medium_plugin);
                assert!(item.loads_archive);
                assert!(item.has_user_metadata);
                assert!(item.is_creation_club_plugin);
                assert!(!item.has_load_after_metadata);
                assert!(!item.has_load_after_user_metadata);
                assert!(item.has_load_order_metadata);
                assert_eq!(vec!["CurrentTag".to_owned()], item.current_tags);
                assert_eq!(vec!["Relev".to_owned()], item.add_tags);
                assert_eq!(vec!["C.Climate".to_owned()], item.remove_tags);
                assert_eq!("Location 1", item.locations[0].name().unwrap());
                assert_eq!("Named", item.locations[1].name().unwrap());
            }

            #[test]
            fn should_label_a_single_unnamed_location() {
                let mut metadata = PluginMetadata::new("test.esp").unwrap();
                metadata.set_locations(vec![Location::new("https://example.com".to_owned())]);

                let game = MockGame {
                    masterlist_metadata: Some(metadata),
                    ..MockGame::default()
                };

                let item = PluginItem::new_with_inspectors(
                    GameId::TES5,
                    &plugin(),
                    &game,
                    None,
                    false,
                    "en",
                )
                .unwrap();

                assert_eq!("Location", item.locations[0].name().unwrap());
            }

            #[test]
            fn should_record_metadata_condition_evaluation_errors() {
                let game = MockGame {
                    fail_user_metadata_evaluation: true,
                    fail_masterlist_metadata_evaluation: true,
                    ..MockGame::default()
                };

                let item = PluginItem::new_with_inspectors(
                    GameId::TES5,
                    &plugin(),
                    &game,
                    None,
                    false,
                    "en",
                )
                .unwrap();

                assert_eq!(
                    vec![
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::ConditionEvalFailed,
                            "\"test.esp\" contains a condition that could not be evaluated. Details: masterlist condition evaluation failed"
                        ),
                        SourcedMessage::from_plain_text(
                            MessageType::Error,
                            MessageSource::ConditionEvalFailed,
                            "\"test.esp\" contains a condition that could not be evaluated. Details: user condition evaluation failed"
                        )
                    ],
                    item.messages
                );
            }
        }
    }

    mod map_from_load_order_data {
        use super::*;

        fn plugin_named(name: &str) -> MockPlugin {
            let mut plugin = plugin();
            plugin.name = name.to_owned();
            plugin.is_light_plugin = false;
            plugin.is_medium_plugin = false;
            plugin
        }

        fn light_plugin(name: &str) -> MockPlugin {
            let mut plugin = plugin();
            plugin.name = name.to_owned();
            plugin.is_light_plugin = true;
            plugin.is_medium_plugin = false;
            plugin
        }

        fn medium_plugin(name: &str) -> MockPlugin {
            let mut plugin = plugin();
            plugin.name = name.to_owned();
            plugin.is_light_plugin = false;
            plugin.is_medium_plugin = true;
            plugin
        }

        #[test]
        fn should_preserve_order_skips_unloaded_plugins_and_maps_active_indices() {
            let names = vec![
                "first.esp",
                "missing.esp",
                "second.esp",
                "inactive.esp",
                "medium.esp",
                "light.esl",
            ];
            let mut plugins = HashMap::new();
            plugins.insert("first.esp".to_owned(), Arc::new(plugin_named("first.esp")));
            plugins.insert(
                "second.esp".to_owned(),
                Arc::new(plugin_named("second.esp")),
            );
            plugins.insert(
                "inactive.esp".to_owned(),
                Arc::new(plugin_named("inactive.esp")),
            );
            plugins.insert("light.esl".to_owned(), Arc::new(light_plugin("light.esl")));
            plugins.insert(
                "medium.esp".to_owned(),
                Arc::new(medium_plugin("medium.esp")),
            );
            let game = MockGame {
                plugins,
                active_plugins: ["first.esp", "second.esp", "light.esl", "medium.esp"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                ..MockGame::default()
            };

            let items =
                map_from_load_order_data(&names, &game, |plugin, load_order_index, is_active| {
                    PluginItem::new_with_inspectors(
                        game.game_id(),
                        plugin,
                        &game,
                        load_order_index,
                        is_active,
                        "en",
                    )
                })
                .unwrap();

            let expected = vec![
                ("first.esp", Some(0), true),
                ("second.esp", Some(1), true),
                ("inactive.esp", None, false),
                ("medium.esp", Some(0), true),
                ("light.esl", Some(0), true),
            ];

            assert_eq!(
                expected,
                items
                    .iter()
                    .map(|item| (item.name.as_str(), item.load_order_index, item.is_active))
                    .collect::<Vec<_>>()
            );
        }
    }
}
