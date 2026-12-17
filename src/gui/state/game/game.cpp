/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2022 Matthew Branigan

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

#include "gui/state/game/game.h"

#include <fmt/ranges.h>

#include <algorithm>
#include <execution>
#include <fstream>
#include <sstream>
#include <unordered_set>

#include "gui/helpers.h"
#include "gui/state/game/helpers.h"
#include "gui/state/logging.h"
#include "gui/string_algorithms.h"
#include "gui/translate.h"
#include "libloot/convert.h"
#include "libloot/plugin.h"
#include "rust/cxx.h"

using std::lock_guard;
using std::mutex;
using std::filesystem::u8path;

namespace fs = std::filesystem;

namespace {
::rust::Str asStr(std::string_view sv) {
  return ::rust::Str(sv.data(), sv.size());
}

::rust::String asString(std::string_view sv) {
  return ::rust::String(sv.data(), sv.size());
}

loot::SourcedMessage toSourcedMessage(
    const loot::rust::SourcedMessage& message) {
  loot::SourcedMessage output;
  // TODO: This is likely to cause trouble to due mismatches, unify the
  // definitions.
  output.source = static_cast<loot::MessageSource>(message.source);
  output.type = static_cast<loot::MessageType>(message.message_type);
  output.text = std::string(message.text);
  return output;
}

loot::rust::SourcedMessage toSourcedMessage(
    const loot::SourcedMessage& message) {
  loot::rust::SourcedMessage output;
  // TODO: This is likely to cause trouble to due mismatches, unify the
  // definitions.
  output.source = static_cast<loot::rust::MessageSource>(message.source);
  output.message_type = static_cast<loot::rust::MessageType>(message.type);
  output.text = std::string(message.text);
  return output;
}

std::filesystem::path toPath(const ::rust::String& string) {
  return std::filesystem::u8path(string.begin(), string.end());
}

std::filesystem::path getLOOTGamePath(const std::filesystem::path& lootDataPath,
                                      std::string_view folderName) {
  return toPath(loot::rust::get_loot_game_path(lootDataPath.u8string(),
                                               asStr(folderName)));
}
}

namespace loot {
std::filesystem::path getMasterlistPath(
    const std::filesystem::path& lootDataPath,
    const GameSettings& settings) {
  return getLOOTGamePath(lootDataPath, settings.getFolderName()) /
         MASTERLIST_FILENAME;
}

void initLootGameFolder(const std::filesystem::path& lootDataPath,
                        const GameSettings& settings) {
  rust::init_loot_game_folder(lootDataPath.u8string(), *settings.innerRef());
}

namespace gui {
Game::Game(GameSettings&& gameSettings,
           const std::filesystem::path& lootDataPath) :
    game_(rust::new_game(gameSettings.cloneInner(), lootDataPath.u8string())),
    settings_(std::move(gameSettings)) {}

Game::Game(Game&& game) noexcept :
    game_(std::move(game.game_)), settings_(std::move(game.settings_)) {}

Game& Game::operator=(Game&& game) noexcept {
  if (&game != this) {
    game_ = std::move(game.game_);
    settings_ = std::move(game.settings_);
  }

  return *this;
}

const GameSettings& Game::getSettings() const { return settings_; }

void Game::setName(std::string_view name) {
  settings_.setName(name);
  game_->settings_mut().set_name(asString(name));
}

void Game::setMinimumHeaderVersion(float minimumHeaderVersion) {
  settings_.setMinimumHeaderVersion(minimumHeaderVersion);
  game_->settings_mut().set_minimum_header_version(minimumHeaderVersion);
}

void Game::setMasterlistSource(std::string_view source) {
  settings_.setMasterlistSource(source);
  game_->settings_mut().set_masterlist_source(asString(source));
}

void Game::setHiddenMessages(const std::vector<HiddenMessage>& hiddenMessages) {
  settings_.setHiddenMessages(hiddenMessages);

  ::rust::Vec<HiddenMessage> vec;
  for (const auto& message : hiddenMessages) {
    vec.push_back(message);
  }

  game_->settings_mut().set_hidden_messages(vec);
}

void Game::hideMessage(std::string_view pluginName,
                       std::string_view messageText) {
  settings_.hideMessage(pluginName, messageText);
  game_->settings_mut().hide_message(asStr(pluginName), asStr(messageText));
}

void Game::loadCreationClubPlugins() { game_->load_creation_club_plugins(); }

bool Game::isCreationClubPlugin(std::string_view pluginName) const {
  return game_->is_creation_club_plugin(asString(pluginName));
}

std::unique_ptr<const PluginInterface> Game::getPlugin(
    std::string_view name) const {
  const auto pluginOpt = game_->plugin(asStr(name));
  if (!pluginOpt->is_some()) {
    return nullptr;
  }

  try {
    return std::make_unique<Plugin>(
        std::move(pluginOpt->as_ref().boxed_clone()));
  } catch (const ::rust::Error& e) {
    throw std::runtime_error(e.what());
  }
}

std::vector<std::unique_ptr<const PluginInterface>> Game::getPlugins() const {
  std::vector<std::unique_ptr<const PluginInterface>> plugins;
  for (const auto& pluginRef : game_->plugins()) {
    plugins.push_back(
        std::make_unique<Plugin>(std::move(pluginRef->boxed_clone())));
  }

  return plugins;
}

std::vector<SourcedMessage> Game::checkInstallValidity(
    const PluginInterface& plugin,
    const PluginMetadata& metadata,
    std::string_view language) const {
  const auto messages = game_->check_install_validity(
      dynamic_cast<const Plugin&>(plugin).innerRef(),
      *convert(metadata),
      asStr(language));

  std::vector<SourcedMessage> output;
  for (const auto& message : messages) {
    output.push_back(::toSourcedMessage(message));
  }

  return output;
}

void Game::redatePlugins() { game_->redate_plugins(); }

void Game::backUpCurrentLoadOrder(std::string_view name) const {
  game_->create_load_order_backup(asStr(name));
}

std::vector<LoadOrderBackup> Game::findLoadOrderBackups() const {
  auto backups = game_->find_load_order_backups();

  std::vector<LoadOrderBackup> results;
  for (const auto& backup : backups) {
    LoadOrderBackup result;
    result.path = std::string(backup.name);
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

void Game::loadAllInstalledPlugins(bool headersOnly) {
  game_->load_all_installed_plugins(headersOnly);
}

bool Game::arePluginsFullyLoaded() const {
  return game_->are_plugins_fully_loaded();
}

bool Game::supportsLightPlugins() const {
  return game_->supports_light_plugins();
}

bool Game::supportsMediumPlugins() const {
  return game_->supports_medium_plugins();
}

fs::path Game::getMasterlistPath() const {
  return toPath(game_->masterlist_path());
}

std::filesystem::path Game::getActivePluginsFilePath() const {
  return toPath(game_->active_plugins_file_path());
}

std::filesystem::path Game::getOldMessagesPath() const {
  return toPath(game_->old_messages_path());
}

fs::path Game::getUserlistPath() const {
  return toPath(game_->userlist_path());
}

fs::path Game::getGroupNodePositionsPath() const {
  return toPath(game_->group_node_positions_path());
}

std::vector<std::string> Game::getLoadOrder() const {
  const auto vec = game_->load_order();

  std::vector<std::string> loadOrder;
  for (const auto& item : vec) {
    loadOrder.push_back(std::string(item));
  }

  return loadOrder;
}

void Game::setLoadOrder(const std::vector<std::string>& loadOrder) {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : loadOrder) {
    loadOrderStrs.push_back(::rust::Str(string));
  }

  game_->set_load_order(::rust::Slice<const ::rust::Str>(loadOrderStrs));
}

std::string Game::getLoadOrderAsTextTable() const {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : game_->load_order()) {
    loadOrderStrs.push_back(::rust::Str(string));
  }

  return std::string(game_->load_order_as_text_table(
      ::rust::Slice<const ::rust::Str>(loadOrderStrs)));
}

std::string Game::getLoadOrderAsTextTable(
    const std::vector<std::string>& loadOrder) const {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : loadOrder) {
    loadOrderStrs.push_back(::rust::Str(string));
  }

  return std::string(game_->load_order_as_text_table(
      ::rust::Slice<const ::rust::Str>(loadOrderStrs)));
}

bool Game::isPluginActive(const std::string& pluginName) const {
  return game_->is_plugin_active(asStr(pluginName));
}

std::optional<short> Game::getActiveLoadOrderIndex(
    const PluginInterface& plugin,
    const std::vector<std::string>& loadOrder) const {
  std::vector<::rust::Str> loadOrderStrs;
  for (const auto& string : loadOrder) {
    loadOrderStrs.push_back(::rust::Str(string));
  }

  const auto optional = game_->active_load_order_index(
      dynamic_cast<const Plugin&>(plugin).innerRef(),
      ::rust::Slice<const ::rust::Str>(loadOrderStrs));

  if (optional.isSome) {
    // TODO: Make this return a uint32_t.
    return static_cast<short>(optional.value);
  }

  return std::nullopt;
}

bool Game::isLoadOrderAmbiguous() const {
  return game_->is_load_order_ambiguous();
}

std::vector<std::string> Game::sortPlugins() {
  return convert<std::string, ::rust::String>(game_->sort_plugins());
}

void Game::incrementSortCount() { game_->increment_sort_count(); }

void Game::decrementSortCount() { game_->decrement_sort_count(); }

std::vector<SourcedMessage> Game::getMessages(
    std::string_view language,
    bool warnOnCaseSensitivePaths) const {
  const auto messages =
      game_->messages(asStr(language), warnOnCaseSensitivePaths);

  std::vector<SourcedMessage> output;

  for (const auto& message : messages) {
    output.push_back(::toSourcedMessage(message));
  }

  return output;
}

void Game::loadMetadata(const std::filesystem::path& preludePath) {
  game_->load_metadata(preludePath.u8string());
}

void Game::checkForRecoveredGroups() { game_->check_for_recovered_groups(); }

std::vector<std::string> Game::getKnownBashTags() const {
  return convert<std::string, ::rust::String>(game_->known_bash_tags());
}

std::vector<Group> Game::getGroups() const {
  std::vector<Group> output;
  for (const auto& group : game_->groups()) {
    output.push_back(convert(*group));
  }
  return output;
}

std::vector<Group> Game::getMasterlistGroups() const {
  std::vector<Group> output;
  for (const auto& group : game_->masterlist_groups()) {
    output.push_back(convert(*group));
  }
  return output;
}

std::vector<Group> Game::getUserGroups() const {
  std::vector<Group> output;
  for (const auto& group : game_->user_groups()) {
    output.push_back(convert(*group));
  }
  return output;
}

std::optional<PluginMetadata> Game::getMasterlistMetadata(
    std::string_view pluginName,
    bool evaluateConditions) const {
  const auto optional =
      game_->masterlist_metadata(asStr(pluginName), evaluateConditions);

  if (optional->is_some()) {
    return convert(optional->as_ref());
  }

  return std::nullopt;
}

std::optional<PluginMetadata> Game::getNonUserMetadata(
    const PluginInterface& plugin) const {
  const auto optional =
      game_->non_user_metadata(reinterpret_cast<const rust::Plugin&>(plugin));

  if (optional->is_some()) {
    return convert(optional->as_ref());
  }

  return std::nullopt;
}

std::optional<PluginMetadata> Game::getUserMetadata(
    std::string_view pluginName,
    bool evaluateConditions) const {
  const auto optional =
      game_->user_metadata(asStr(pluginName), evaluateConditions);

  if (optional->is_some()) {
    return convert(optional->as_ref());
  }

  return std::nullopt;
}

void Game::setUserGroups(const std::vector<Group>& groups) {
  game_->set_user_groups(convert<rust::Group, Group>(groups));
}

void Game::addUserMetadata(const PluginMetadata& metadata) {
  game_->add_user_metadata(convert(metadata));
}

void Game::clearUserMetadata(std::string_view pluginName) {
  game_->clear_user_metadata(asStr(pluginName));
}

void Game::clearAllUserMetadata() { game_->clear_all_user_metadata(); }

void Game::saveUserMetadata() { game_->save_user_metadata(); }

bool Game::fileExists(std::string_view filePath) const {
  return game_->file_exists(asStr(filePath));
}

std::string Game::getMetadataAsBBCodeYaml(std::string_view pluginName) const {
  auto logger = getLogger();
  if (logger) {
    logger->debug("Copying metadata for plugin {}", pluginName);
  }

  // Get metadata from masterlist and userlist.
  PluginMetadata metadata(pluginName);

  auto masterlistMetadata = getMasterlistMetadata(pluginName);
  auto userMetadata = getUserMetadata(pluginName);

  if (userMetadata.has_value()) {
    if (masterlistMetadata.has_value()) {
      userMetadata.value().MergeMetadata(masterlistMetadata.value());
    }
    metadata = userMetadata.value();
  } else if (masterlistMetadata.has_value()) {
    metadata = masterlistMetadata.value();
  }

  return "[spoiler][code]\n" + metadata.AsYaml() + "\n[/code][/spoiler]";
}

void Game::appendMessage(const SourcedMessage& message) {
  game_->append_message(::toSourcedMessage(message));
}
}
}
