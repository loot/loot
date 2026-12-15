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

#ifndef LOOT_GUI_STATE_GAME_GAME
#define LOOT_GUI_STATE_GAME_GAME

#include <filesystem>
#include <optional>
#include <string>

#include "gui/sourced_message.h"
#include "gui/state/change_count.h"
#include "gui/state/game/game_settings.h"
#include "gui/state/game/load_order_backup.h"
#include "loot/api.h"

namespace loot {
std::filesystem::path getMasterlistPath(
    const std::filesystem::path& lootDataPath,
    const GameSettings& settings);

void initLootGameFolder(const std::filesystem::path& lootDataPath_,
                        const GameSettings& settings);

namespace gui {
class Game {
public:
  Game(GameSettings&& gameSettings, const std::filesystem::path& lootDataPath);
  Game(const Game& game) = delete;
  Game(Game&& game) noexcept;
  ~Game() = default;

  Game& operator=(const Game& game) = delete;
  Game& operator=(Game&& game) noexcept;

  const GameSettings& getSettings() const;
  void setName(std::string_view name);
  void setMinimumHeaderVersion(float minimumHeaderVersion);
  void setMasterlistSource(std::string_view source);
  void setHiddenMessages(const std::vector<HiddenMessage>& hiddenMessages);
  void hideMessage(std::string_view pluginName, std::string_view messageText);

  void loadCreationClubPlugins();
  bool isCreationClubPlugin(std::string_view pluginName) const;

  std::unique_ptr<const PluginInterface> getPlugin(std::string_view name) const;
  std::vector<std::unique_ptr<const PluginInterface>> getPlugins() const;
  std::vector<SourcedMessage> checkInstallValidity(
      const PluginInterface& plugin,
      const PluginMetadata& metadata,
      std::string_view language) const;

  void redatePlugins();  // Change timestamps to match load order (Skyrim only).

  void backUpCurrentLoadOrder(std::string_view name) const;
  std::vector<LoadOrderBackup> findLoadOrderBackups() const;

  void loadAllInstalledPlugins(
      bool headersOnly);  // Loads all installed plugins.
  bool arePluginsFullyLoaded()
      const;  // Checks if the game's plugins have already been loaded.
  bool supportsLightPlugins() const;
  bool supportsMediumPlugins() const;

  std::filesystem::path getMasterlistPath() const;
  std::filesystem::path getUserlistPath() const;
  std::filesystem::path getGroupNodePositionsPath() const;
  std::filesystem::path getActivePluginsFilePath() const;
  std::filesystem::path getOldMessagesPath() const;

  std::vector<std::string> getLoadOrder() const;
  void setLoadOrder(const std::vector<std::string>& loadOrder);

  bool isPluginActive(const std::string& pluginName) const;
  std::optional<short> getActiveLoadOrderIndex(
      const PluginInterface& plugin,
      const std::vector<std::string>& loadOrder) const;

  bool isLoadOrderAmbiguous() const;

  std::vector<std::string> sortPlugins();

  void incrementSortCount();
  void decrementSortCount();

  std::vector<SourcedMessage> getMessages(std::string_view language,
                                          bool warnOnCaseSensitivePaths) const;
  void appendMessage(const SourcedMessage& message);

  void loadMetadata(const std::filesystem::path& preludePath);
  void checkForRecoveredGroups();
  std::vector<std::string> getKnownBashTags() const;

  std::vector<Group> getGroups() const;
  std::vector<Group> getMasterlistGroups() const;
  std::vector<Group> getUserGroups() const;

  std::optional<PluginMetadata> getMasterlistMetadata(
      std::string_view pluginName,
      bool evaluateConditions = false) const;
  std::optional<PluginMetadata> getUserMetadata(
      std::string_view pluginName,
      bool evaluateConditions = false) const;
  std::optional<PluginMetadata> getNonUserMetadata(
      const PluginInterface& plugin) const;

  bool evaluateConstraint(const File& file) const;

  void setUserGroups(const std::vector<Group>& groups);
  void addUserMetadata(const PluginMetadata& metadata);
  void clearUserMetadata(std::string_view pluginName);
  void clearAllUserMetadata();
  void saveUserMetadata();

  std::string getLoadOrderAsTextTable() const;
  std::string getLoadOrderAsTextTable(
      const std::vector<std::string>& loadOrder) const;

  bool fileExists(std::string_view file) const;

  std::string getMetadataAsBBCodeYaml(std::string_view pluginName) const;

private:
  std::filesystem::path getLOOTGamePath() const;
  std::filesystem::path getBackupsPath() const;
  std::vector<std::filesystem::path> getInstalledPluginPaths() const;
  std::optional<std::filesystem::path> resolveGameFilePath(
      std::string_view pluginName) const;

  void appendMessages(const std::vector<SourcedMessage>& messages);
  void removeMessagesFrom(const std::set<MessageSource>& sources);

  void loadCurrentLoadOrderState();

  GameSettings settings_;
  // Use Filename to benefit from libloot's case-insensitive comparisons.
  std::set<Filename> creationClubPlugins_;
  std::unique_ptr<GameInterface> gameHandle_;
  std::vector<SourcedMessage> messages_;
  std::filesystem::path lootDataPath_;
  ChangeCount sortCount_;
  bool pluginsFullyLoaded_{false};
  bool supportsLightPlugins_{false};
};
}

}

#endif
