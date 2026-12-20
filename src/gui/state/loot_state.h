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

#ifndef LOOT_GUI_STATE_LOOT_STATE
#define LOOT_GUI_STATE_LOOT_STATE

#include "gui/state/change_count.h"
#include "gui/state/game/games_manager.h"
#include "gui/state/loot_paths.h"
#include "gui/state/loot_settings.h"
#include "gui/state/state_interface.h"

namespace loot {
class LootState : public GamesManager, public StateInterface {
public:
  LootState(LootPaths&& paths);

  void init(std::string_view cmdLineGame,
            const std::filesystem::path& cmdLineGamePath,
            bool autoSort);

  bool isFirstRun() const override;

  const std::vector<SourcedMessage>& getInitMessages() const override;

  std::vector<InstalledGame> getInstalledGames() const override;

  bool hasUnappliedChanges() const override;
  void incrementUnappliedChangeCount() override;
  void decrementUnappliedChangeCount() override;

  std::optional<std::filesystem::path> createLOOTDataBackup() const;

  // Settings
  /////////////

  std::string getCurrentLanguageLocale() const override;
  std::string getTheme() const override;
  std::string getPreludeSource() const override;
  bool isAutoSortEnabled() const override;
  bool isMasterlistUpdateBeforeSortEnabled() const override;
  bool isLootUpdateCheckEnabled() const override;
  bool isNoSortingChangesDialogEnabled() const override;

  FilterSettings getFilters() const override;
  std::optional<WindowPosition> getMainWindowPosition() const override;
  std::optional<WindowPosition> getGroupsEditorWindowPosition() const override;
  std::optional<WindowPosition> getCompareLoadOrdersWindowPosition()
      const override;
  GeneralSettings getGeneralSettings() const override;
  std::vector<GameSettings> getGameSettings() const override;
  std::vector<Language> getLanguages() const override;

  void storeMainWindowPosition(const WindowPosition& position) override;
  void storeGroupsEditorWindowPosition(const WindowPosition& position) override;
  void storeCompareLoadOrdersWindowPosition(
      const WindowPosition& position) override;
  void storeFilters(const FilterSettings& filters) override;
  void recordCurrentGameHiddenMessages() override;
  void recordSettings(const GeneralSettings& generalSettings,
                      const std::vector<GameSettings>& gameSettings) override;
  void updateLastGame() override;
  void updateLastVersion() override;
  void saveSettings() override;

  // Paths
  //////////

  std::filesystem::path getLootDataPath() const override;
  std::filesystem::path getThemesPath() const override;
  std::filesystem::path getPreludePath() const override;
  std::filesystem::path getReadmePath() const override;

  // Current Game
  /////////////////

  bool hasCurrentGame() const override;

  GameId getCurrentGameId() const override;
  std::string getCurrentGameName() const override;
  std::string getCurrentGameFolderName() const override;
  bool doesCurrentGameSupportLightPlugins() const override;
  bool doesCurrentGameSupportMediumPlugins() const override;

  std::vector<HiddenMessage> getCurrentGameHiddenMessages()
      const override;
  bool pluginHasHiddenMessages(std::string_view pluginName) const override;
  bool hasHiddenGeneralMessages() const override;

  void setCurrentGameHiddenMessages(
      const std::vector<HiddenMessage>& hiddenMessages) override;
  void hideCurrentGameMessage(std::string_view pluginName,
                              std::string_view messageText) override;

  std::filesystem::path getCurrentGameActivePluginsFilePath() const override;
  bool isCurrentGameLoadOrderAmbiguous() const override;
  std::vector<std::string> getCurrentGameLoadOrder() const override;
  std::string getCurrentGameLoadOrderAsTextTable() const override;
  std::string getCurrentGameLoadOrderAsTextTable(
      const std::vector<std::string>& pluginNames) const override;
  std::vector<LoadOrderBackup> findCurrentGameLoadOrderBackups() const override;

  void setCurrentGameLoadOrder(
      const std::vector<std::string>& loadOrder) override;
  void backUpCurrentLoadOrder(std::string_view name) override;
  void redateCurrentGamePlugins() override;

  std::string getCurrentGameMasterlistSource() const override;
  std::filesystem::path getCurrentGameMasterlistPath() const override;
  std::filesystem::path getCurrentGameOldMessagesPath() const override;
  FileRevisionSummary createMasterlistRevisionSummary() const override;

  size_t getCurrentGamePluginCount() const override;
  bool currentGameFileExists(std::string_view file) const override;

  std::vector<SourcedMessage> getCurrentGameGeneralMessages() const override;
  std::vector<std::string> getCurrentGameKnownBashTags() const override;
  std::vector<Group> getCurrentGameMasterlistGroups() const override;
  std::vector<Group> getCurrentGameUserGroups() const override;
  std::vector<std::string> getCurrentGameGroupNames() const override;
  std::optional<PluginMetadata> getCurrentGameUserMetadata(
      std::string_view pluginName) const override;
  std::optional<PluginMetadata> getCurrentGameNonUserMetadata(
      std::string_view pluginName) const override;
  std::string getMetadataAsBBCodeYaml(
      std::string_view pluginName) const override;

  void loadCurrentGameMetadata() override;
  void checkForCurrentGameRecoveredGroups() override;
  void appendCurrentGameMessage(const SourcedMessage& message) override;
  void setCurrentGameUserGroups(const std::vector<Group>& groups) override;
  void addCurrentGameUserMetadata(const PluginMetadata& metadata) override;
  void applyCurrentGameUserMetadata(
      const PluginMetadata& userMetadata) override;
  std::optional<PluginItem> clearPluginMetadata(
      std::string_view pluginName) override;
  std::vector<PluginItem> clearAllCurrentGameMetadata() override;
  void saveCurrentGameUserMetadata() override;

  std::vector<GroupNodePosition> loadGroupNodePositions() const override;
  void saveGroupNodePositions(
      const std::vector<GroupNodePosition>& positions) const override;

  std::vector<std::pair<std::string, std::optional<short>>> cancelSort()
      override;
  void applySortedLoadOrder(
      const std::vector<std::string>& pluginNames) override;

  std::optional<PluginItem> createPluginItem(
      std::string_view pluginName,
      const std::vector<std::string>& loadOrder) const override;

  std::vector<PluginItem> createPluginItems() const override;

  // Queries
  ////////////

  std::unique_ptr<Query> createChangeGameQuery(
      std::string_view folderName,
      std::function<void(std::string)>&& sendProgressUpdate) override;

  std::unique_ptr<Query> createGetGameDataQuery(
      std::function<void(std::string)>&& sendProgressUpdate) override;

  std::unique_ptr<Query> createGetOverlappingPluginsQuery(
      std::string_view pluginName) override;

  std::unique_ptr<Query> createSortPluginsQuery(
      std::function<void(std::string)>&& sendProgressUpdate) override;

private:
  GameSettings findGameSettings(std::string_view folderName) const;

  void enrichAndStoreGameSettings(
      const std::vector<GameSettings>& gamesSettings);

  std::vector<std::function<SourcedMessage(void)>> loadSettings();
  void applyCliOptions(std::string_view gameFolderName,
                       const std::filesystem::path& gamePath,
                       bool autoSort);
  void setInitialGame(std::string_view cliGameValue);

  bool isInstalled(const GameSettings& gameSettings) const override;

  gui::Game createGameObject(GameSettings&& gameSettings) override;

  std::optional<GameSettings> getInitialGameSettings(
      std::string_view cliGameValue) const;

  LootPaths paths_;
  std::vector<std::filesystem::path> xboxGamingRootPaths_;
  std::vector<std::string> preferredUILanguages_;
  std::vector<SourcedMessage> initMessages_;
  LootSettings settings_;
  ChangeCount unappliedChangeCount_;
  bool autoSort_{false};
  std::optional<std::pair<std::string, std::filesystem::path>>
      gamePathOverride_;
};
}

#endif
