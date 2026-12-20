/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2026 Oliver Hamlet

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

#ifndef LOOT_GUI_STATE_STATE_INTERFACE
#define LOOT_GUI_STATE_STATE_INTERFACE

#include <loot/metadata/group.h>
#include <loot/metadata/plugin_metadata.h>

#include <filesystem>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "gui/plugin_item.h"
#include "gui/qt/helpers.h"
#include "gui/query/query.h"
#include "gui/sourced_message.h"
#include "gui/state/game/game_id.h"
#include "gui/state/game/game_settings.h"
#include "gui/state/game/group_node_positions.h"
#include "gui/state/game/load_order_backup.h"
#include "gui/state/loot_settings.h"

namespace loot {
struct InstalledGame {
  std::string name;
  std::string folderName;
};

class StateInterface {
public:
  StateInterface() = default;
  StateInterface(const StateInterface&) = delete;
  StateInterface(StateInterface&&) = delete;

  virtual ~StateInterface() = default;

  StateInterface& operator=(const StateInterface&) = delete;
  StateInterface& operator=(StateInterface&&) = delete;

  virtual bool isFirstRun() const = 0;

  virtual const std::vector<SourcedMessage>& getInitMessages() const = 0;

  virtual std::vector<InstalledGame> getInstalledGames() const = 0;

  virtual bool hasUnappliedChanges() const = 0;
  virtual void incrementUnappliedChangeCount() = 0;
  virtual void decrementUnappliedChangeCount() = 0;

  virtual std::optional<std::filesystem::path> createLOOTDataBackup() const = 0;

  // Settings
  /////////////

  virtual std::string getCurrentLanguageLocale() const = 0;
  virtual std::string getTheme() const = 0;
  virtual std::string getPreludeSource() const = 0;
  virtual bool isAutoSortEnabled() const = 0;
  virtual bool isMasterlistUpdateBeforeSortEnabled() const = 0;
  virtual bool isLootUpdateCheckEnabled() const = 0;
  virtual bool isNoSortingChangesDialogEnabled() const = 0;

  virtual FilterSettings getFilters() const = 0;
  virtual std::optional<WindowPosition> getMainWindowPosition() const = 0;
  virtual std::optional<WindowPosition> getGroupsEditorWindowPosition()
      const = 0;
  virtual std::optional<WindowPosition> getCompareLoadOrdersWindowPosition()
      const = 0;
  virtual GeneralSettings getGeneralSettings() const = 0;
  virtual std::vector<GameSettings> getGameSettings() const = 0;
  virtual std::vector<Language> getLanguages() const = 0;

  virtual void storeMainWindowPosition(const WindowPosition& position) = 0;
  virtual void storeGroupsEditorWindowPosition(
      const WindowPosition& position) = 0;
  virtual void storeCompareLoadOrdersWindowPosition(
      const WindowPosition& position) = 0;
  virtual void storeFilters(const FilterSettings& filters) = 0;
  virtual void recordCurrentGameHiddenMessages() = 0;
  virtual void recordSettings(
      const GeneralSettings& generalSettings,
      const std::vector<GameSettings>& gameSettings) = 0;
  virtual void updateLastGame() = 0;
  virtual void updateLastVersion() = 0;
  virtual void saveSettings() = 0;

  // Paths
  //////////

  virtual std::filesystem::path getLootDataPath() const = 0;
  virtual std::filesystem::path getThemesPath() const = 0;
  virtual std::filesystem::path getPreludePath() const = 0;
  virtual std::filesystem::path getReadmePath() const = 0;

  // Current Game
  /////////////////

  virtual bool hasCurrentGame() const = 0;

  virtual GameId getCurrentGameId() const = 0;
  virtual std::string getCurrentGameName() const = 0;
  virtual std::string getCurrentGameFolderName() const = 0;
  virtual bool doesCurrentGameSupportLightPlugins() const = 0;
  virtual bool doesCurrentGameSupportMediumPlugins() const = 0;

  virtual std::vector<HiddenMessage> getCurrentGameHiddenMessages()
      const = 0;
  virtual bool pluginHasHiddenMessages(std::string_view pluginName) const = 0;
  virtual bool hasHiddenGeneralMessages() const = 0;

  virtual void setCurrentGameHiddenMessages(
      const std::vector<HiddenMessage>& hiddenMessages) = 0;
  virtual void hideCurrentGameMessage(std::string_view pluginName,
                                      std::string_view messageText) = 0;

  virtual std::filesystem::path getCurrentGameActivePluginsFilePath() const = 0;
  virtual bool isCurrentGameLoadOrderAmbiguous() const = 0;
  virtual std::vector<std::string> getCurrentGameLoadOrder() const = 0;
  virtual std::string getCurrentGameLoadOrderAsTextTable() const = 0;
  virtual std::string getCurrentGameLoadOrderAsTextTable(
      const std::vector<std::string>& pluginNames) const = 0;
  virtual std::vector<LoadOrderBackup> findCurrentGameLoadOrderBackups()
      const = 0;

  virtual void setCurrentGameLoadOrder(
      const std::vector<std::string>& loadOrder) = 0;
  virtual void backUpCurrentLoadOrder(std::string_view name) = 0;
  virtual void redateCurrentGamePlugins() = 0;

  virtual std::string getCurrentGameMasterlistSource() const = 0;
  virtual std::filesystem::path getCurrentGameMasterlistPath() const = 0;
  virtual std::filesystem::path getCurrentGameOldMessagesPath() const = 0;
  virtual FileRevisionSummary createMasterlistRevisionSummary() const = 0;

  virtual size_t getCurrentGamePluginCount() const = 0;
  virtual bool currentGameFileExists(std::string_view file) const = 0;

  virtual std::vector<SourcedMessage> getCurrentGameGeneralMessages() const = 0;
  virtual std::vector<std::string> getCurrentGameKnownBashTags() const = 0;
  virtual std::vector<Group> getCurrentGameMasterlistGroups() const = 0;
  virtual std::vector<Group> getCurrentGameUserGroups() const = 0;
  virtual std::vector<std::string> getCurrentGameGroupNames() const = 0;
  virtual std::optional<PluginMetadata> getCurrentGameUserMetadata(
      std::string_view pluginName) const = 0;
  virtual std::optional<PluginMetadata> getCurrentGameNonUserMetadata(
      std::string_view pluginName) const = 0;
  virtual std::string getMetadataAsBBCodeYaml(
      std::string_view pluginName) const = 0;

  virtual void loadCurrentGameMetadata() = 0;
  virtual void checkForCurrentGameRecoveredGroups() = 0;
  virtual void appendCurrentGameMessage(const SourcedMessage& message) = 0;
  virtual void setCurrentGameUserGroups(const std::vector<Group>& groups) = 0;
  virtual void addCurrentGameUserMetadata(const PluginMetadata& metadata) = 0;
  virtual void applyCurrentGameUserMetadata(
      const PluginMetadata& userMetadata) = 0;
  virtual std::optional<PluginItem> clearPluginMetadata(
      std::string_view pluginName) = 0;
  virtual std::vector<PluginItem> clearAllCurrentGameMetadata() = 0;
  virtual void saveCurrentGameUserMetadata() = 0;

  virtual std::vector<GroupNodePosition> loadGroupNodePositions() const = 0;
  virtual void saveGroupNodePositions(
      const std::vector<GroupNodePosition>& positions) const = 0;

  virtual std::vector<std::pair<std::string, std::optional<short>>>
  cancelSort() = 0;
  virtual void applySortedLoadOrder(
      const std::vector<std::string>& pluginNames) = 0;

  virtual std::optional<PluginItem> createPluginItem(
      std::string_view pluginName,
      const std::vector<std::string>& loadOrder) const = 0;
  virtual std::vector<PluginItem> createPluginItems() const = 0;

  // Queries
  ////////////

  virtual std::unique_ptr<Query> createChangeGameQuery(
      std::string_view folderName,
      std::function<void(std::string)>&& sendProgressUpdate) = 0;

  virtual std::unique_ptr<Query> createGetGameDataQuery(
      std::function<void(std::string)>&& sendProgressUpdate) = 0;

  virtual std::unique_ptr<Query> createGetOverlappingPluginsQuery(
      std::string_view pluginName) = 0;

  virtual std::unique_ptr<Query> createSortPluginsQuery(
      std::function<void(std::string)>&& sendProgressUpdate) = 0;
};
}

#endif
