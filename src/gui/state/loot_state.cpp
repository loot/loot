/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet

    This file is part of LOOT.

    LOOT is free software: you can redistribute
    it and/or modify it under the terms of the GNU General Public License
    as published by the Free Software Foundation, either version 3 of
    the License, or (at your option) any later version.

    LOOT is distributed in the hope that it will
    be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with LOOT.  If not, see
    <https://www.gnu.org/licenses/>.
    */

#include "gui/state/loot_state.h"

#include <fmt/format.h>

#include <QtCore/QDateTime>

#include "gui/helpers.h"
#include "gui/qt/helpers.h"
#include "gui/query/queries.h"
#include "gui/state/game/detection.h"
#include "gui/state/game/group_node_positions.h"
#include "gui/state/logging.h"
#include "gui/state/loot_paths.h"
#include "gui/translate.h"
#include "gui/version.h"
#include "libloot/convert.h"
#include "loot-cxx/src/lib.rs.h"

using fmt::format;
using std::exception;

namespace fs = std::filesystem;

extern "C" {
void sendProgressUpdateWrapper(const char* messageStart,
                               size_t messageLength,
                               void* context) noexcept {
  typedef std::function<void(std::string)> ProgressCallback;

  ProgressCallback& callback = *static_cast<ProgressCallback*>(context);
  callback(std::string(messageStart, messageLength));
}
}

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

loot::rust::SourcedMessage toSourcedMessage(
    const loot::SourcedMessage& message) {
  loot::rust::SourcedMessage output;
  output.source = message.source;
  output.message_type = loot::convert(message.type);
  output.text = std::string(message.text);
  return output;
}
}

namespace loot {
LootState::LootState(LootPaths&& paths) :
    state_(rust::new_loot_state(rust::new_loot_paths(
        paths.getL10nPath().parent_path().parent_path().u8string(),
        paths.getLootDataPath().u8string()))) {}

void LootState::init(std::string_view cmdLineGame,
                     const std::filesystem::path& cmdLineGamePath,
                     bool autoSort) {
  state_->init(asStr(cmdLineGame),
               cmdLineGamePath.u8string(),
               autoSort);
}

bool LootState::isFirstRun() const { return state_->is_first_run(); }

std::vector<SourcedMessage> LootState::getInitMessages() const {
  return toSourcedMessages(state_->init_messages());
}

std::vector<InstalledGame> LootState::getInstalledGames() const {
  std::vector<InstalledGame> installedGames;
  for (const auto& game : state_->get_installed_games()) {
    InstalledGame installedGame;
    installedGame.name = std::string(game.name);
    installedGame.folderName = std::string(game.folder_name);
    installedGames.push_back(installedGame);
  }

  return installedGames;
}

bool LootState::hasUnappliedChanges() const {
  return state_->has_unapplied_changes();
}

void LootState::incrementUnappliedChangeCount() {
  return state_->increment_unapplied_change_count();
}

void LootState::decrementUnappliedChangeCount() {
  return state_->decrement_unapplied_change_count();
}

std::optional<std::filesystem::path> LootState::createLOOTDataBackup() const {
  auto zipPath = state_->create_loot_data_backup();

  return std::filesystem::u8path(zipPath.begin(), zipPath.end());
}

std::string LootState::getCurrentLanguageLocale() const {
  return std::string(state_->get_current_language_locale());
}

std::string LootState::getTheme() const {
  return std::string(state_->get_theme());
}

std::string LootState::getPreludeSource() const {
  return std::string(state_->get_prelude_source());
}

bool LootState::isAutoSortEnabled() const {
  return state_->is_auto_sort_enabled();
}

bool LootState::isMasterlistUpdateBeforeSortEnabled() const {
  return state_->is_masterlist_update_before_sort_enabled();
}

bool LootState::isLootUpdateCheckEnabled() const {
  return state_->is_loot_update_check_enabled();
}

bool LootState::isNoSortingChangesDialogEnabled() const {
  return state_->is_no_sorting_changes_dialog_enabled();
}

FilterSettings LootState::getFilters() const { return state_->get_filters(); }

std::optional<WindowPosition> LootState::getMainWindowPosition() const {
  auto result = state_->get_main_window_position();
  if (result.isSome) {
    return result.value;
  }

  return std::nullopt;
}

std::optional<WindowPosition> LootState::getGroupsEditorWindowPosition() const {
  auto result = state_->get_groups_editor_window_position();
  if (result.isSome) {
    return result.value;
  }

  return std::nullopt;
}

std::optional<WindowPosition> LootState::getCompareLoadOrdersWindowPosition()
    const {
  auto result = state_->get_compare_load_orders_window_position();
  if (result.isSome) {
    return result.value;
  }

  return std::nullopt;
}

GeneralSettings LootState::getGeneralSettings() const {
  return state_->get_general_settings();
}

std::vector<GameSettings> LootState::getGameSettings() const {
  std::vector<GameSettings> vector;
  for (const auto& settings : state_->get_game_settings()) {
    vector.push_back(GameSettings(settings->boxed_clone()));
  }

  return vector;
}

std::vector<Language> LootState::getLanguages() const {
  std::vector<Language> languages;
  for (auto&& language : state_->get_languages()) {
    languages.push_back(language);
  }

  return languages;
}

void LootState::storeMainWindowPosition(const WindowPosition& position) {
  state_->store_main_window_position(position);
}

void LootState::storeGroupsEditorWindowPosition(
    const WindowPosition& position) {
  state_->store_groups_editor_window_position(position);
}

void LootState::storeCompareLoadOrdersWindowPosition(
    const WindowPosition& position) {
  state_->store_compare_load_orders_window_position(position);
}

void LootState::storeFilters(const FilterSettings& filters) {
  state_->store_filters(filters);
}

void LootState::recordCurrentGameHiddenMessages() {
  state_->record_current_game_hidden_messages();
}

void LootState::recordSettings(const GeneralSettings& generalSettings,
                               const std::vector<GameSettings>& gameSettings) {
  ::rust::Vec<::rust::Box<rust::GameSettings>> rustGameSettings;
  for (const auto& game : gameSettings) {
    rustGameSettings.push_back(game.cloneInner());
  }

  state_->record_settings(generalSettings, std::move(rustGameSettings));
}

void LootState::updateLastGame() { state_->update_last_game(); }

void LootState::updateLastVersion() { state_->update_last_version(); }

void LootState::saveSettings() { state_->save_settings(); }

std::filesystem::path LootState::getLootDataPath() const {
  auto path = state_->loot_data_path();
  return std::filesystem::u8path(path.begin(), path.end());
}

std::filesystem::path LootState::getThemesPath() const {
  auto path = state_->themes_path();
  return std::filesystem::u8path(path.begin(), path.end());
}

std::filesystem::path LootState::getPreludePath() const {
  auto path = state_->prelude_path();
  return std::filesystem::u8path(path.begin(), path.end());
}

std::filesystem::path LootState::getReadmePath() const {
  auto path = state_->readme_path();
  return std::filesystem::u8path(path.begin(), path.end());
}

bool LootState::hasCurrentGame() const { return state_->has_current_game(); }

GameId LootState::getCurrentGameId() const { return state_->current_game_id(); }

std::string LootState::getCurrentGameName() const {
  return std::string(state_->current_game_name());
}

std::string LootState::getCurrentGameFolderName() const {
  return std::string(state_->current_game_folder_name());
}

bool LootState::doesCurrentGameSupportLightPlugins() const {
  return state_->does_current_game_support_light_plugins();
}

bool LootState::doesCurrentGameSupportMediumPlugins() const {
  return state_->does_current_game_support_medium_plugins();
}

std::vector<HiddenMessage> LootState::getCurrentGameHiddenMessages() const {
  std::vector<HiddenMessage> vector;
  for (auto&& hidden : state_->current_game_hidden_messages()) {
    vector.push_back(hidden);
  }

  return vector;
}

bool LootState::pluginHasHiddenMessages(std::string_view pluginName) const {
  return state_->plugin_has_hidden_messages(asStr(pluginName));
}

bool LootState::hasHiddenGeneralMessages() const {
  return state_->has_hidden_general_messages();
}

void LootState::setCurrentGameHiddenMessages(
    const std::vector<HiddenMessage>& hiddenMessages) {
  ::rust::Vec<HiddenMessage> vec;
  for (const auto& message : hiddenMessages) {
    vec.push_back(message);
  }

  state_->set_current_game_hidden_messages(vec);
}

void LootState::hideCurrentGameMessage(std::string_view pluginName,
                                       std::string_view messageText) {
  state_->hide_current_game_message(asStr(pluginName), asStr(messageText));
}

std::filesystem::path LootState::getCurrentGameActivePluginsFilePath() const {
  auto path = state_->current_game_active_plugins_file_path();

  return std::filesystem::u8path(path.begin(), path.end());
}

bool LootState::isCurrentGameLoadOrderAmbiguous() const {
  return state_->is_current_game_load_order_ambiguous();
}

std::vector<std::string> LootState::getCurrentGameLoadOrder() const {
  std::vector<std::string> loadOrder;
  for (const auto& item : state_->current_game_load_order()) {
    loadOrder.push_back(std::string(item));
  }

  return loadOrder;
}

std::string LootState::getCurrentGameLoadOrderAsTextTable() const {
  return std::string(state_->current_game_given_load_order_as_text_table());
}

std::string LootState::getCurrentGameLoadOrderAsTextTable(
    const std::vector<std::string>& pluginNames) const {
  std::vector<::rust::Str> strs;
  for (const auto& name : pluginNames) {
    strs.push_back(name);
  }

  return std::string(state_->current_game_load_order_as_text_table(
      ::rust::Slice<const ::rust::Str>(strs)));
}

std::vector<LoadOrderBackup> LootState::findCurrentGameLoadOrderBackups()
    const {
  auto backups = state_->find_current_game_load_order_backups();

  std::vector<LoadOrderBackup> results;
  for (const auto& backup : backups) {
    LoadOrderBackup result;
    result.path =
        std::filesystem::u8path(backup.path.begin(), backup.path.end());
    result.name = std::string(backup.name);
    result.unixTimestampMs = backup.unix_timestamp_ms;
    result.autoDelete = backup.auto_delete;

    for (const auto& str : backup.load_order) {
      result.loadOrder.push_back(std::string(str));
    }

    results.push_back(result);
  }

  return results;
}

void LootState::setCurrentGameLoadOrder(
    const std::vector<std::string>& loadOrder) {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : loadOrder) {
    loadOrderStrs.push_back(::rust::Str(string));
  }

  state_->set_current_game_load_order(
      ::rust::Slice<const ::rust::Str>(loadOrderStrs));
}

void LootState::backUpCurrentLoadOrder(std::string_view name) {
  state_->back_up_current_load_order(asStr(name));
}

void LootState::redateCurrentGamePlugins() {
  state_->redate_current_game_plugins();
}

std::string LootState::getCurrentGameMasterlistSource() const {
  return std::string(state_->current_game_masterlist_source());
}

std::filesystem::path LootState::getCurrentGameMasterlistPath() const {
  auto path = state_->current_game_masterlist_path();

  return std::filesystem::u8path(path.begin(), path.end());
}

std::filesystem::path LootState::getCurrentGameOldMessagesPath() const {
  auto path = state_->current_game_old_messages_path();

  return std::filesystem::u8path(path.begin(), path.end());
}

FileRevisionSummary LootState::createMasterlistRevisionSummary() const {
  return getFileRevisionSummary(this->getCurrentGameMasterlistPath(),
                                FileType::Masterlist);
}

size_t LootState::getCurrentGamePluginCount() const {
  return state_->current_game_plugin_count();
}

bool LootState::currentGameFileExists(std::string_view file) const {
  return state_->current_game_file_exists(asStr(file));
}

std::vector<SourcedMessage> LootState::getCurrentGameGeneralMessages() const {
  return toSourcedMessages(state_->current_game_general_messages());
}

std::vector<std::string> LootState::getCurrentGameKnownBashTags() const {
  return convert(state_->current_game_known_bash_tags());
}

std::vector<Group> LootState::getCurrentGameMasterlistGroups() const {
  std::vector<Group> groups;
  for (const auto& group : state_->current_game_masterlist_groups()) {
    groups.push_back(convert(*group));
  }

  return groups;
}

std::vector<Group> LootState::getCurrentGameUserGroups() const {
  std::vector<Group> groups;
  for (const auto& group : state_->current_game_user_groups()) {
    groups.push_back(convert(*group));
  }

  return groups;
}

std::vector<std::string> LootState::getCurrentGameGroupNames() const {
  return convert(state_->current_game_group_names());
}

std::optional<PluginMetadata> LootState::getCurrentGameUserMetadata(
    std::string_view pluginName) const {
  auto result = state_->current_game_user_metadata(asStr(pluginName));

  if (result->is_some()) {
    return convert(result->as_ref());
  }

  return std::nullopt;
}

std::optional<PluginMetadata> LootState::getCurrentGameNonUserMetadata(
    std::string_view pluginName) const {
  auto result = state_->current_game_non_user_metadata(asStr(pluginName));

  if (result->is_some()) {
    return convert(result->as_ref());
  }

  return std::nullopt;
}

std::string LootState::getMetadataAsBBCodeYaml(
    std::string_view pluginName) const {
  return std::string(state_->metadata_as_bbcode_yaml(asStr(pluginName)));
}

void LootState::loadCurrentGameMetadata() {
  state_->load_current_game_metadata();
}

void LootState::checkForCurrentGameRecoveredGroups() {
  state_->check_for_current_game_recovered_groups();
}

void LootState::appendCurrentGameMessage(const SourcedMessage& message) {
  state_->append_current_game_message(toSourcedMessage(message));
}

void LootState::setCurrentGameUserGroups(const std::vector<Group>& groups) {
  state_->set_current_game_user_groups(convert<rust::Group, Group>(groups));
}

void LootState::addCurrentGameUserMetadata(const PluginMetadata& metadata) {
  state_->add_current_game_user_metadata(convert(metadata));
}

void LootState::applyCurrentGameUserMetadata(
    const PluginMetadata& userMetadata) {
  state_->apply_current_game_user_metadata(convert(userMetadata));
}

std::optional<PluginItem> LootState::clearPluginMetadata(
    std::string_view pluginName) {
  auto result = state_->clear_current_game_user_metadata(asStr(pluginName));

  if (result->is_some()) {
    return toPluginItem(result->take());
  }

  return std::nullopt;
}

std::vector<PluginItem> LootState::clearAllCurrentGameMetadata() {
  std::vector<PluginItem> items;
  for (const auto& item : state_->clear_all_current_game_user_metadata()) {
    items.push_back(toPluginItem(item));
  }
  return items;
}

void LootState::saveCurrentGameUserMetadata() {
  state_->save_current_game_user_metadata();
}

std::vector<GroupNodePosition> LootState::loadGroupNodePositions() const {
  std::vector<GroupNodePosition> nodePositions;

  for (const auto& position : state_->load_group_node_positions()) {
    GroupNodePosition gnp;
    gnp.groupName = std::string(position.group_name);
    gnp.x = position.x;
    gnp.y = position.y;
    nodePositions.push_back(gnp);
  }

  return nodePositions;
}

void LootState::saveGroupNodePositions(
    const std::vector<GroupNodePosition>& positions) const {
  ::rust::Vec<rust::NamedNodePosition> rustPositions;

  for (const auto& position : positions) {
    rust::NamedNodePosition nnp;
    nnp.group_name = position.groupName;
    nnp.x = position.x;
    nnp.y = position.y;
    rustPositions.push_back(nnp);
  }

  state_->save_group_node_positions(rustPositions);
}

std::vector<std::pair<std::string, std::optional<short>>>
LootState::cancelSort() {
  std::vector<std::pair<std::string, std::optional<short>>> pairs;
  for (const auto& result : state_->cancel_sort()) {
    auto index = result.hasLoadOrderIndex
                     ? std::optional(static_cast<short>(result.loadOrderIndex))
                     : std::nullopt;
    pairs.push_back({std::string(result.name), index});
  }

  return pairs;
}

void LootState::applySortedLoadOrder(
    const std::vector<std::string>& pluginNames) {
  auto loadOrder = convert(pluginNames);
  state_->apply_sorted_load_order(
      ::rust::Slice<const ::rust::String>(loadOrder));
}

std::optional<PluginItem> LootState::createPluginItem(
    std::string_view pluginName,
    const std::vector<std::string>& loadOrder) const {
  auto rustLoadOrder = convert(loadOrder);
  auto result = state_->create_plugin_item(
      asStr(pluginName), ::rust::Slice<const ::rust::String>(rustLoadOrder));

  if (result->is_some()) {
    return toPluginItem(result->take());
  }

  return std::nullopt;
}

std::vector<PluginItem> LootState::createPluginItems() const {
  std::vector<PluginItem> items;
  for (const auto& item : state_->create_plugin_items()) {
    items.push_back(toPluginItem(item));
  }
  return items;
}

std::unique_ptr<Query> LootState::createChangeGameQuery(
    std::string_view folderName,
    std::function<void(std::string)>&& sendProgressUpdate) {
  auto progressUpdatePtr =
      std::make_unique<std::function<void(std::string)>>(sendProgressUpdate);
  auto ptrForRust = progressUpdatePtr.get();

  return std::make_unique<OpaqueQuery>(
      state_->create_change_game_query(
          asStr(folderName),
          reinterpret_cast<rust::ProgressCallback*>(sendProgressUpdateWrapper),
          reinterpret_cast<rust::QueryContext*>(ptrForRust)),
      std::move(progressUpdatePtr));
}

std::unique_ptr<Query> LootState::createGetGameDataQuery(
    std::function<void(std::string)>&& sendProgressUpdate) {
  auto progressUpdatePtr =
      std::make_unique<std::function<void(std::string)>>(sendProgressUpdate);
  auto ptrForRust = progressUpdatePtr.get();

  return std::make_unique<OpaqueQuery>(
      state_->create_get_game_data_query(
          reinterpret_cast<rust::ProgressCallback*>(sendProgressUpdateWrapper),
          reinterpret_cast<rust::QueryContext*>(ptrForRust)),
      std::move(progressUpdatePtr));
}

std::unique_ptr<Query> LootState::createGetOverlappingPluginsQuery(
    std::string_view pluginName) {
  auto query = state_->create_get_overlapping_plugins_query(asStr(pluginName));

  return std::make_unique<OpaqueQuery>(
      state_->create_get_overlapping_plugins_query(asStr(pluginName)),
      std::unique_ptr<std::function<void(std::string)>>());
}

std::unique_ptr<Query> LootState::createSortPluginsQuery(
    std::function<void(std::string)>&& sendProgressUpdate) {
  auto progressUpdatePtr =
      std::make_unique<std::function<void(std::string)>>(sendProgressUpdate);
  auto ptrForRust = progressUpdatePtr.get();

  return std::make_unique<OpaqueQuery>(
      state_->create_sort_plugins_query(
          reinterpret_cast<rust::ProgressCallback*>(sendProgressUpdateWrapper),
          reinterpret_cast<rust::QueryContext*>(ptrForRust)),
      std::move(progressUpdatePtr));
}
}
