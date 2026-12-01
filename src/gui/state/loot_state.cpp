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
#include <boost/locale/generator.hpp>

#include "gui/backup.h"
#include "gui/helpers.h"
#include "gui/qt/helpers.h"
#include "gui/query/queries.h"
#include "gui/state/game/detection.h"
#include "gui/state/game/group_node_positions.h"
#include "gui/state/logging.h"
#include "gui/state/loot_paths.h"
#include "gui/translate.h"
#include "gui/version.h"

using fmt::format;
using std::exception;

namespace fs = std::filesystem;

namespace {

loot::SourcedMessage createInitErrorMessage(std::string_view text) {
  return loot::createPlainTextSourcedMessage(
      loot::MessageType::error, loot::MessageSource::init, text);
}

std::vector<std::filesystem::path> findXboxGamingRootPaths() {
#ifdef _WIN32
  std::vector<std::filesystem::path> xboxGamingRootPaths;

  try {
    for (const auto& driveRootPath : loot::getDriveRootPaths()) {
      const auto xboxGamingRootPath =
          loot::findXboxGamingRootPath(driveRootPath);
      if (xboxGamingRootPath.has_value()) {
        xboxGamingRootPaths.push_back(xboxGamingRootPath.value());
      }
    }
  } catch (const exception& e) {
    const auto logger = loot::getLogger();
    if (logger) {
      logger->error("Failed to find Xbox gaming root paths: {}", e.what());
    }
  }

  return xboxGamingRootPaths;
#else
  // Games cannot be installed from the Microsoft Store on non-Windows
  // platforms. While the logic above would be able to detect Xbox Gaming root
  // paths on mounted Windows drives, game install detection would not work
  // correctly as it would be unable to find/choose the appropriate local app
  // data directory to use for each game, as there's no way of knowing which
  // Windows user is intended. As such, it's better to just avoid MS Store game
  // detection entirely. There is still legacy install detection logic, but that
  // will do nothing as it relies on Registry interactions that similarly find
  // no matches.
  return {};
#endif
}

std::locale generateLocaleForTranslations(
    std::string_view language,
    const std::filesystem::path& l10nPath) {
  const auto logger = loot::getLogger();
  if (logger) {
    logger->debug("Generating locale for language {} using messages path {}",
                  language,
                  l10nPath.u8string());
  }

  boost::locale::generator gen;
  gen.add_messages_path(l10nPath.u8string());
  gen.add_messages_domain("loot");
  return gen(std::string(language) + ".UTF-8");
}
}

namespace loot {
LootState::LootState(LootPaths&& paths) :
    paths_(paths),
    xboxGamingRootPaths_(findXboxGamingRootPaths()),
    preferredUILanguages_(getPreferredUILanguages()) {}

void LootState::init(std::string_view cmdLineGame,
                     const std::filesystem::path& cmdLineGamePath,
                     bool autoSort) {
  const auto lazyMessageCreators = loadSettings();

  enableDebugLogging(settings_.isDebugLoggingEnabled());

  // Now that settings have been loaded, set the locale again to handle
  // translations.
  if (settings_.getLanguage() != MessageContent::DEFAULT_LANGUAGE) {
    std::locale::global(generateLocaleForTranslations(settings_.getLanguage(),
                                                      paths_.getL10nPath()));
  }

  for (const auto& lazyMessageCreator : lazyMessageCreators) {
    initMessages_.push_back(lazyMessageCreator());
  }

  if (preferredUILanguages_.empty() && settings_.getLanguage().size() > 1) {
    preferredUILanguages_ = {settings_.getLanguage()};
  }

  applyCliOptions(cmdLineGame, cmdLineGamePath, autoSort);

  // Detect installed games.
  enrichAndStoreGameSettings(settings_.getGameSettings());

  setInitialGame(cmdLineGame);
}

bool LootState::isFirstRun() const {
  return settings_.getLastVersion() != getLootVersion();
}

const std::vector<SourcedMessage>& LootState::getInitMessages() const {
  return initMessages_;
}

std::vector<InstalledGame> LootState::getInstalledGames() const {
  const auto logger = getLogger();

  std::vector<InstalledGame> installedGames;
  for (const auto& gameSettings : settings_.getGameSettings()) {
    if (isInstalled(gameSettings)) {
      auto folderName = gameSettings.getFolderName();
      if (logger) {
        logger->trace("Recording installed game folder name: {}", folderName);
      }

      InstalledGame installedGame;
      installedGame.name = gameSettings.getName();
      installedGame.folderName = folderName;
      installedGames.push_back(installedGame);
    }
  }

  return installedGames;
}

bool LootState::hasUnappliedChanges() const {
  return unappliedChangeCount_.isNonZero();
}

void LootState::incrementUnappliedChangeCount() {
  unappliedChangeCount_.increment();
}

void LootState::decrementUnappliedChangeCount() {
  unappliedChangeCount_.decrement();
}

std::optional<std::filesystem::path> LootState::createLOOTDataBackup() const {
  auto backupBasename =
      "LOOT-backup-" +
      QDateTime::currentDateTime().toString("yyyyMMddThhmmss").toStdString();

  auto sourceDir = paths_.getLootDataPath();
  auto destDir = sourceDir / "backups" / backupBasename;

  loot::createBackup(sourceDir, destDir);

  if (!std::filesystem::exists(destDir)) {
    return std::nullopt;
  }

  auto zipPath = compressDirectory(destDir);

  std::filesystem::remove_all(destDir);

  return zipPath;
}

std::string LootState::getCurrentLanguageLocale() const {
  return settings_.getLanguage();
}

std::string LootState::getTheme() const { return settings_.getTheme(); }

std::string LootState::getPreludeSource() const {
  return settings_.getPreludeSource();
}

bool LootState::isAutoSortEnabled() const { return autoSort_; }

bool LootState::isMasterlistUpdateBeforeSortEnabled() const {
  return settings_.isMasterlistUpdateBeforeSortEnabled();
}

bool LootState::isLootUpdateCheckEnabled() const {
  return settings_.isLootUpdateCheckEnabled();
}

bool LootState::isNoSortingChangesDialogEnabled() const {
  return settings_.isNoSortingChangesDialogEnabled();
}

const FilterSettings& LootState::getFilters() const {
  return settings_.getFilters();
}

std::optional<WindowPosition> LootState::getMainWindowPosition() const {
  return settings_.getMainWindowPosition();
}

std::optional<WindowPosition> LootState::getGroupsEditorWindowPosition() const {
  return settings_.getGroupsEditorWindowPosition();
}

std::optional<WindowPosition> LootState::getCompareLoadOrdersWindowPosition()
    const {
  return settings_.getCompareLoadOrdersWindowPosition();
}

const GeneralSettings& LootState::getGeneralSettings() const {
  return settings_.getGeneralSettings();
}

const std::vector<GameSettings>& LootState::getGameSettings() const {
  return settings_.getGameSettings();
}

const std::vector<Language>& LootState::getLanguages() const {
  return settings_.getLanguages();
}

void LootState::storeMainWindowPosition(const WindowPosition& position) {
  settings_.storeMainWindowPosition(position);
}

void LootState::storeGroupsEditorWindowPosition(
    const WindowPosition& position) {
  settings_.storeGroupsEditorWindowPosition(position);
}

void LootState::storeCompareLoadOrdersWindowPosition(
    const WindowPosition& position) {
  settings_.storeCompareLoadOrdersWindowPosition(position);
}

void LootState::storeFilters(const FilterSettings& filters) {
  settings_.storeFilters(filters);
}

void LootState::recordCurrentGameHiddenMessages() {
  const auto& gameSettings = this->getCurrentGame().getSettings();
  auto folderName = gameSettings.getFolderName();
  auto gameSettingsList = settings_.getGameSettings();
  for (auto& settings : gameSettingsList) {
    if (settings.getFolderName() == folderName) {
      settings.setHiddenMessages(gameSettings.getHiddenMessages());
      break;
    }
  }
  settings_.storeGameSettings(gameSettingsList);
}

void LootState::recordSettings(const GeneralSettings& generalSettings,
                               const std::vector<GameSettings>& gameSettings) {
  auto& settings = settings_;

  settings.storeGeneralSettings(generalSettings);

  this->enrichAndStoreGameSettings(gameSettings);
}

void LootState::updateLastGame() {
  settings_.storeLastGame(this->getCurrentGame().getSettings().getFolderName());
}

void LootState::updateLastVersion() { settings_.updateLastVersion(); }

void LootState::saveSettings() { settings_.save(paths_.getSettingsPath()); }

std::filesystem::path LootState::getLootDataPath() const {
  return paths_.getLootDataPath();
}

std::filesystem::path LootState::getThemesPath() const {
  return paths_.getThemesPath();
}

std::filesystem::path LootState::getPreludePath() const {
  return paths_.getPreludePath();
}

std::filesystem::path LootState::getReadmePath() const {
  return paths_.getReadmePath();
}

bool LootState::hasCurrentGame() const {
  return GamesManager::hasCurrentGame();
}

GameId LootState::getCurrentGameId() const {
  return this->getCurrentGame().getSettings().getId();
}

std::string LootState::getCurrentGameName() const {
  return this->getCurrentGame().getSettings().getName();
}

std::string LootState::getCurrentGameFolderName() const {
  return this->getCurrentGame().getSettings().getFolderName();
}

bool LootState::doesCurrentGameSupportLightPlugins() const {
  return this->getCurrentGame().supportsLightPlugins();
}

bool LootState::doesCurrentGameSupportMediumPlugins() const {
  return this->getCurrentGame().supportsMediumPlugins();
}

const std::vector<HiddenMessage>& LootState::getCurrentGameHiddenMessages()
    const {
  return this->getCurrentGame().getSettings().getHiddenMessages();
}

bool LootState::pluginHasHiddenMessages(std::string_view pluginName) const {
  return this->getCurrentGame().getSettings().pluginHasHiddenMessages(
      pluginName);
}

bool LootState::hasHiddenGeneralMessages() const {
  return this->getCurrentGame().getSettings().hasHiddenGeneralMessages();
}

void LootState::setCurrentGameHiddenMessages(
    const std::vector<HiddenMessage>& hiddenMessages) {
  this->getCurrentGame().getSettings().setHiddenMessages(hiddenMessages);
}

void LootState::hideCurrentGameMessage(std::string_view pluginName,
                                       std::string_view messageText) {
  this->getCurrentGame().getSettings().hideMessage(pluginName, messageText);
}

bool LootState::isCurrentGameLoadOrderAmbiguous() const {
  return this->getCurrentGame().isLoadOrderAmbiguous();
}

std::vector<std::string> LootState::getCurrentGameLoadOrder() const {
  return this->getCurrentGame().getLoadOrder();
}

std::string LootState::getCurrentGameLoadOrderAsTextTable() const {
  return this->getCurrentGame().getLoadOrderAsTextTable();
}

std::string LootState::getCurrentGameLoadOrderAsTextTable(
    const std::vector<std::string>& pluginNames) const {
  return this->getCurrentGame().getLoadOrderAsTextTable(pluginNames);
}

std::vector<LoadOrderBackup> LootState::findCurrentGameLoadOrderBackups()
    const {
  return this->getCurrentGame().findLoadOrderBackups();
}

void LootState::setCurrentGameLoadOrder(
    const std::vector<std::string>& loadOrder) {
  this->getCurrentGame().setLoadOrder(loadOrder);
}

void LootState::backUpCurrentLoadOrder(std::string_view name) {
  this->getCurrentGame().backUpCurrentLoadOrder(name);
}

void LootState::redateCurrentGamePlugins() {
  this->getCurrentGame().redatePlugins();
}

std::string LootState::getCurrentGameMasterlistSource() const {
  return this->getCurrentGame().getSettings().getMasterlistSource();
}

std::filesystem::path LootState::getCurrentGameMasterlistPath() const {
  return this->getCurrentGame().getMasterlistPath();
}

std::filesystem::path LootState::getCurrentGameOldMessagesPath() const {
  return this->getCurrentGame().getOldMessagesPath();
}

FileRevisionSummary LootState::createMasterlistRevisionSummary() const {
  return getFileRevisionSummary(this->getCurrentGame().getMasterlistPath(),
                                FileType::Masterlist);
}

size_t LootState::getCurrentGamePluginCount() const {
  return this->getCurrentGame().getPlugins().size();
}

bool LootState::currentGameFileExists(std::string_view file) const {
  return this->getCurrentGame().fileExists(file);
}

std::vector<SourcedMessage> LootState::getCurrentGameGeneralMessages() const {
  return this->getCurrentGame().getMessages(
      settings_.getLanguage(),
      settings_.isWarnOnCaseSensitiveGamePathsEnabled());
}

std::vector<std::string> LootState::getCurrentGameKnownBashTags() const {
  return this->getCurrentGame().getKnownBashTags();
}

std::vector<Group> LootState::getCurrentGameMasterlistGroups() const {
  return this->getCurrentGame().getMasterlistGroups();
}

std::vector<Group> LootState::getCurrentGameUserGroups() const {
  return this->getCurrentGame().getUserGroups();
}

std::vector<std::string> LootState::getCurrentGameGroupNames() const {
  std::vector<std::string> groupNames;
  for (const auto& group : this->getCurrentGame().getGroups()) {
    groupNames.push_back(group.GetName());
  }

  return groupNames;
}

std::optional<PluginMetadata> LootState::getCurrentGameUserMetadata(
    std::string_view pluginName) const {
  return this->getCurrentGame().getUserMetadata(pluginName);
}

std::optional<PluginMetadata> LootState::getCurrentGameNonUserMetadata(
    std::string_view pluginName) const {
  const auto plugin = this->getCurrentGame().getPlugin(pluginName);
  if (!plugin) {
    return std::nullopt;
  }
  return this->getCurrentGame().getNonUserMetadata(*plugin);
}

std::string LootState::getMetadataAsBBCodeYaml(
    std::string_view pluginName) const {
  return loot::getMetadataAsBBCodeYaml(this->getCurrentGame(), pluginName);
}

void LootState::loadCurrentGameMetadata() {
  this->getCurrentGame().loadMetadata(paths_.getPreludePath());
}

void LootState::checkForCurrentGameRecoveredGroups() {
  this->getCurrentGame().checkForRecoveredGroups();
}

void LootState::appendCurrentGameMessage(const SourcedMessage& message) {
  this->getCurrentGame().appendMessage(message);
}

void LootState::setCurrentGameUserGroups(const std::vector<Group>& groups) {
  this->getCurrentGame().setUserGroups(groups);
}

void LootState::addCurrentGameUserMetadata(const PluginMetadata& metadata) {
  this->getCurrentGame().addUserMetadata(metadata);
}

void LootState::applyCurrentGameUserMetadata(
    const PluginMetadata& userMetadata) {
  const auto logger = getLogger();

  if (userMetadata.HasNameOnly()) {
    if (logger) {
      logger->trace("Erasing the existing userlist entry.");
    }
    this->getCurrentGame().clearUserMetadata(userMetadata.GetName());

  } else {
    if (logger) {
      logger->trace("Adding new metadata to new userlist entry.");
    }
    this->getCurrentGame().addUserMetadata(userMetadata);
  }

  this->getCurrentGame().saveUserMetadata();
}

std::optional<PluginItem> LootState::clearPluginMetadata(
    std::string_view pluginName) {
  return loot::clearPluginUserMetadata(
      this->getCurrentGame(), settings_.getLanguage(), pluginName);
}

std::vector<PluginItem> LootState::clearAllCurrentGameMetadata() {
  return loot::clearAllUserMetadata(this->getCurrentGame(),
                                    settings_.getLanguage());
}

void LootState::saveCurrentGameUserMetadata() {
  this->getCurrentGame().saveUserMetadata();
}

std::vector<GroupNodePosition> LootState::loadGroupNodePositions() const {
  const auto path = this->getCurrentGame().getGroupNodePositionsPath();
  return loot::loadGroupNodePositions(path);
}

void LootState::saveGroupNodePositions(
    const std::vector<GroupNodePosition>& positions) const {
  const auto path = this->getCurrentGame().getGroupNodePositionsPath();
  loot::saveGroupNodePositions(path, positions);
}

std::vector<std::pair<std::string, std::optional<short>>>
LootState::cancelSort() {
  return loot::cancelSort(this->getCurrentGame(), unappliedChangeCount_);
}

void LootState::applySortedLoadOrder(
    const std::vector<std::string>& pluginNames) {
  loot::applySortedLoadOrder(
      this->getCurrentGame(), unappliedChangeCount_, pluginNames);
}

std::optional<PluginItem> LootState::createPluginItem(
    std::string_view pluginName,
    const std::vector<std::string>& loadOrder) const {
  const auto& game = this->getCurrentGame();

  auto plugin = game.getPlugin(pluginName);
  if (plugin) {
    return PluginItem(game.getSettings().getId(),
                      *plugin,
                      game,
                      game.getActiveLoadOrderIndex(*plugin, loadOrder),
                      game.isPluginActive(plugin->GetName()),
                      settings_.getLanguage());
  }

  return std::nullopt;
}

std::vector<PluginItem> LootState::createPluginItems() const {
  return loot::getPluginItems(this->getCurrentGame().getLoadOrder(),
                              this->getCurrentGame(),
                              settings_.getLanguage());
}

std::unique_ptr<Query> LootState::createChangeGameQuery(
    std::string_view folderName,
    std::function<void(std::string)>&& sendProgressUpdate) {
  return std::make_unique<ChangeGameQuery>(*this,
                                           this->findGameSettings(folderName),
                                           paths_.getPreludePath(),
                                           settings_.getLanguage(),
                                           std::move(sendProgressUpdate));
}

std::unique_ptr<Query> LootState::createGetGameDataQuery(
    std::function<void(std::string)>&& sendProgressUpdate) {
  return std::make_unique<GetGameDataQuery>(this->getCurrentGame(),
                                            paths_.getPreludePath(),
                                            settings_.getLanguage(),
                                            std::move(sendProgressUpdate));
}

std::unique_ptr<Query> LootState::createGetOverlappingPluginsQuery(
    std::string_view pluginName) {
  return std::make_unique<GetOverlappingPluginsQuery>(
      this->getCurrentGame(), settings_.getLanguage(), pluginName);
}

std::unique_ptr<Query> LootState::createSortPluginsQuery(
    std::function<void(std::string)>&& sendProgressUpdate) {
  return std::make_unique<SortPluginsQuery>(this->getCurrentGame(),
                                            unappliedChangeCount_,
                                            settings_.getLanguage(),
                                            std::move(sendProgressUpdate));
}

GameSettings LootState::findGameSettings(std::string_view folderName) const {
  const auto& gamesSettings = settings_.getGameSettings();
  auto it = std::find_if(gamesSettings.begin(),
                         gamesSettings.end(),
                         [&](const GameSettings& settings) {
                           return settings.getFolderName() == folderName;
                         });

  if (it == gamesSettings.end()) {
    const auto logger = getLogger();
    if (logger) {
      logger->error("Could not find settings for game with folder name {}",
                    folderName);
    }
    throw std::runtime_error(fmt::format(
        "Could not find settings for game with folder name {}", folderName));
  }

  return *it;
}

void LootState::enrichAndStoreGameSettings(
    const std::vector<GameSettings>& gamesSettings) {
  auto allGamesSettings = findInstalledGames(
      gamesSettings, xboxGamingRootPaths_, preferredUILanguages_);

  updateCurrentGameSettings(allGamesSettings);

  settings_.storeGameSettings(allGamesSettings);
}

std::vector<std::function<SourcedMessage(void)>> LootState::loadSettings() {
  std::vector<std::function<SourcedMessage(void)>> lazyMessageCreators;

  if (fs::exists(paths_.getSettingsPath())) {
    try {
      const auto result =
          settings_.load(paths_.getSettingsPath(), preferredUILanguages_);

      if (result.preludeMigrationFailed) {
        lazyMessageCreators.push_back([]() {
          return createPlainTextSourcedMessage(
              MessageType::warn,
              MessageSource::init,
              translate(
                  "Your masterlist prelude repository URL and branch settings "
                  "could not be migrated! You can check your LOOTDebugLog.txt "
                  "(you can get to it through the File menu) for more "
                  "information."));
        });
      }

      if (result.masterlistMigrationFailed) {
        lazyMessageCreators.push_back([]() {
          return createPlainTextSourcedMessage(
              MessageType::warn,
              MessageSource::init,
              translate("Your masterlist repository URL and branch settings "
                        "could not be migrated! You can check your "
                        "LOOTDebugLog.txt (you can get to it through the File "
                        "menu) for more information."));
        });
      }
    } catch (const exception& e) {
      lazyMessageCreators.push_back([errorMessage = std::string(e.what())]() {
        return createInitErrorMessage(format(
            /* translators: This error is displayed when LOOT is unable to
               load its own settings file. The placeholder is for additional
               detail about what went wrong. */
            translate("Error: Settings parsing failed. {0}"),
            errorMessage));
      });
    }
  } else {
    // There's no settings file on first run (e.g. on Linux, where there's no
    // installer to create one), so pick a language here instead.
    const auto language =
        findPreferredLanguage(preferredUILanguages_, settings_.getLanguages());
    if (language.has_value()) {
      settings_.setLanguage(language.value());
    }
  }

  return lazyMessageCreators;
}

void LootState::applyCliOptions(std::string_view gameFolderName,
                                const std::filesystem::path& gamePath,
                                bool autoSort) {
  if (autoSort && gameFolderName.empty()) {
    initMessages_.push_back(createInitErrorMessage(
        /* translators: --auto-sort and --game are command-line arguments and
           shouldn't be translated. */
        translate("Error: --auto-sort was passed but no --game parameter was "
                  "provided.")));
  } else {
    autoSort_ = autoSort;
  }

  if (!gamePath.empty()) {
    if (gameFolderName.empty()) {
      initMessages_.push_back(createInitErrorMessage(
          /* translators: --game and --game-path are command-line arguments and
             shouldn't be translated. */
          translate("Error: --game-path was passed but no --game parameter was "
                    "provided.")));
    } else {
      gamePathOverride_ = std::make_pair(gameFolderName, gamePath);
    }
  }
}

void LootState::setInitialGame(std::string_view cliGameValue) {
  const auto logger = getLogger();

  auto gameSettings = getInitialGameSettings(cliGameValue);

  if (!gameSettings.has_value()) {
    if (logger) {
      logger->error(
          "Initial game could not be selected: no supported games were "
          "detected");
    }

    initMessages_.push_back(createInitErrorMessage(translate(
        "No supported games were detected. Try running the launcher(s) "
        "for the supported game(s) that you have installed (e.g. press "
        "\"Play\" in Steam or GOG Galaxy), then restarting LOOT.")));

    return;
  }

  if (logger) {
    logger->debug("Selecting game with folder name {}",
                  gameSettings.value().getFolderName());
  }

  // Take a copy of the folder name for the error message before the value is
  // moved.
  const std ::string folderName = gameSettings.value().getFolderName();

  try {
    setCurrentGame(std::move(gameSettings.value()));

    if (logger) {
      logger->debug("Game with folder name {} has been initialised",
                    this->getCurrentGame().getSettings().getFolderName());
    }
  } catch (const exception& e) {
    if (logger) {
      logger->error("Initial game could not be set: {}", e.what());
    }
    initMessages_.push_back(createInitErrorMessage(format(
        translate(
            "The initial game with folder name \"{0}\" could not be set. If it "
            "is installed, try running its launcher then restarting LOOT."),
        folderName)));
  }
}

bool LootState::isInstalled(const GameSettings& gameSettings) const {
  if (gamePathOverride_.has_value() &&
      gamePathOverride_.value().first == gameSettings.getFolderName()) {
    const auto& newGamePath = gamePathOverride_.value().second;

    const auto logger = getLogger();
    if (logger) {
      logger->info(
          "Overriding path for game {} from {} to {} for install check",
          gameSettings.getFolderName(),
          gameSettings.getGamePath().u8string(),
          newGamePath.u8string());
    }

    return loot::isInstalled(gameSettings.getId(),
                             gameSettings.getFolderName(),
                             gameSettings.getMasterFilename(),
                             newGamePath);
  }

  return loot::isInstalled(gameSettings.getId(),
                           gameSettings.getFolderName(),
                           gameSettings.getMasterFilename(),
                           gameSettings.getGamePath());
}

gui::Game LootState::createGameObject(GameSettings&& gameSettings) {
  // Override the game path if an override was provided using CLI parameters.
  if (gamePathOverride_.has_value() &&
      gamePathOverride_.value().first == gameSettings.getFolderName()) {
    const auto& newGamePath = gamePathOverride_.value().second;

    const auto logger = getLogger();
    if (logger) {
      logger->info(
          "Overriding path for game {} from {} to {} when creating game object",
          gameSettings.getFolderName(),
          gameSettings.getGamePath().u8string(),
          newGamePath.u8string());
    }

    gameSettings.setGamePath(newGamePath);
  }

  gui::Game game(std::move(gameSettings), paths_.getLootDataPath());
  initLootGameFolder(paths_.getLootDataPath(), game.getSettings());

  return game;
}

std::optional<GameSettings> LootState::getInitialGameSettings(
    std::string_view cliGameValue) const {
  std::string preferredGame = std::string(cliGameValue);

  if (preferredGame.empty()) {
    // Get preferred game from settings.
    if (settings_.getDefaultGame() != "auto") {
      preferredGame = settings_.getDefaultGame();
    } else if (settings_.getLastGame() != "auto") {
      preferredGame = settings_.getLastGame();
    }
  }

  const auto logger = getLogger();

  std::optional<GameSettings> gameSettings;
  for (const auto& settings : settings_.getGameSettings()) {
    if (!preferredGame.empty() && settings.getFolderName() == preferredGame &&
        isInstalled(settings)) {
      if (logger) {
        logger->trace("Found installed game folder name: {}",
                      settings.getFolderName());
      }

      return settings;
    }

    if (!gameSettings.has_value() && isInstalled(settings)) {
      if (logger) {
        logger->trace("Found installed game folder name: {}",
                      settings.getFolderName());
      }

      gameSettings = settings;
    }
  }

  return gameSettings;
}

}
