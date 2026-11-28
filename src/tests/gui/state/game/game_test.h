/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet
    Copyright (C) 2024 Dirk Stolle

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

#ifndef LOOT_TESTS_GUI_STATE_GAME_GAME_TEST
#define LOOT_TESTS_GUI_STATE_GAME_GAME_TEST

#include <QtCore/QFile>
#include <QtCore/QJsonArray>
#include <QtCore/QJsonDocument>
#include <QtCore/QJsonObject>
#include <boost/locale/generator.hpp>
#include <fstream>

#include "gui/state/game/game.h"
#include "gui/state/game/helpers.h"
#include "gui/translate.h"
#include "tests/common_game_test_fixture.h"
#include "tests/gui/test_helpers.h"

namespace loot::test {
class CreationClubPluginsTest : public FilesystemTest {
protected:
  static constexpr std::string_view CC_PLUGIN_NAME{"ccPlugin.esp"};

  std::filesystem::path cccPath{rootPath_ / "Skyrim.ccc"};
};

TEST_F(CreationClubPluginsTest,
       loadShouldClearCCPluginSetIfCCCFileDoesNotExist) {
  std::ofstream out(cccPath);
  out << CC_PLUGIN_NAME;
  out.close();

  CreationClubPlugins ccPlugins;

  ccPlugins.load(GameId::tes5se, rootPath_);

  EXPECT_TRUE(ccPlugins.isCreationClubPlugin(CC_PLUGIN_NAME));

  ccPlugins.load(GameId::tes5se, rootPath_);

  std::filesystem::remove(cccPath);

  ccPlugins.load(GameId::tes5se, rootPath_);

  EXPECT_FALSE(ccPlugins.isCreationClubPlugin(CC_PLUGIN_NAME));
}

TEST_F(CreationClubPluginsTest, loadShouldTrimCRLFLineEndingsFromCCCFileLines) {
  CreationClubPlugins ccPlugins;

  std::ofstream out(cccPath, std::ios::out | std::ios::binary);
  out << CC_PLUGIN_NAME << "\r\n";
  out.close();

  ccPlugins.load(GameId::tes5se, rootPath_);

  EXPECT_TRUE(ccPlugins.isCreationClubPlugin(CC_PLUGIN_NAME));
}
}

namespace loot::test {
using ::loot::gui::Game;

std::vector<std::string> readBackedUpLoadOrder(
    const std::filesystem::path& backupPath) {
  auto file = QFile(QString::fromStdString(backupPath.u8string()));

  if (!file.open(QIODevice::ReadOnly | QIODevice::Text)) {
    throw std::runtime_error("Failed to open file at " + backupPath.u8string() +
                             " due to " + file.errorString().toStdString());
  }
  const auto content = file.readAll();
  file.close();

  const auto plugins =
      QJsonDocument::fromJson(content).object().value("loadOrder").toArray();

  std::vector<std::string> loadOrder;
  for (const auto plugin : plugins) {
    const auto pluginName = plugin.toString();
    if (!pluginName.isEmpty()) {
      loadOrder.push_back(pluginName.toStdString());
    }
  }

  return loadOrder;
}

SourcedMessage recoveredGroupMessage(std::string_view groupName) {
  return SourcedMessage{
      MessageType::warn,
      MessageSource::recoveredGroup,
      fmt::format("The group \"{0}\" has been removed from the masterlist but "
                  "was referenced by user metadata. It has been renamed to "
                  "\"{1}\" and reintroduced as a user group.",
                  groupName,
                  std::string(groupName) + " (Recovered)")};
}

class GameTest : public loot::test::CommonGameTestFixture,
                 public testing::WithParamInterface<GameId> {
protected:
  GameTest() :
      CommonGameTestFixture(GetParam()),
      defaultGameSettings(GameSettings(GetParam(), u8"non\u00C1sciiFolder")
                              .setMinimumHeaderVersion(0.0f)
                              .setGamePath(gamePath)
                              .setGameLocalPath(localPath)) {
#ifndef _WIN32
    // Do some preliminary locale / UTF-8 support setup, as GetMessages()
    // indirectly calls boost::locale::to_lower().
    boost::locale::generator gen;
    std::locale::global(gen("en.UTF-8"));
#endif
  }

  void createMorrowindIni() const {
    if (GetParam() == GameId::tes3) {
      // Avoid an error reading the load order.
      touch(gamePath / "Morrowind.ini");
    }
  }

  Game createInitialisedGame() const {
    Game game(GameSettings(defaultGameSettings), lootDataPath);
    initLootGameFolder(lootDataPath, game.getSettings());
    return game;
  }

  std::optional<std::filesystem::path> getCCCPath() {
    switch (GetParam()) {
      case GameId::tes5se:
        return gamePath / "Skyrim.ccc";
      case GameId::fo4:
        return gamePath / "Fallout4.ccc";
      case GameId::starfield:
        return gamePath / "Starfield.ccc";
      default:
        return std::nullopt;
    }
  }

  std::vector<std::filesystem::path> findLoadOrderBackups(
      const Game& game) const {
    using std::filesystem::u8path;

    const auto parentPath = lootDataPath / u8path("games") /
                            u8path(game.getSettings().getFolderName()) /
                            "backups";

    if (!std::filesystem::exists(parentPath)) {
      return {};
    }

    std::vector<std::filesystem::path> paths;

    for (const auto& entry : std::filesystem::directory_iterator(parentPath)) {
      const auto filename = entry.path().filename().u8string();
      if (boost::starts_with(filename, "loadorder.") &&
          boost::ends_with(filename, ".json")) {
        paths.push_back(entry.path());
      }
    }

    std::sort(paths.begin(), paths.end());

    return paths;
  }

  uint32_t getBlankEsmCrc() const {
    switch (GetParam()) {
      case GameId::tes3:
      case GameId::openmw:
        return 0x790DC6FB;
      case GameId::tes4:
      case GameId::nehrim:
      case GameId::oblivionRemastered:
        return 0x374E2A6F;
      default:
        return 0x6A1273DC;
    }
  }

  GameSettings defaultGameSettings;
};

// Pass an empty first argument, as it's a prefix for the test instantiation,
// but we only have the one so no prefix is necessary.
INSTANTIATE_TEST_SUITE_P(,
                         GameTest,
                         ::testing::Values(GameId::tes3,
                                           GameId::tes4,
                                           GameId::tes5,
                                           GameId::fo3,
                                           GameId::fonv,
                                           GameId::fo4,
                                           GameId::fo4vr,
                                           GameId::tes5se,
                                           GameId::tes5vr));

TEST_P(GameTest, constructingFromGameSettingsShouldUseTheirValues) {
  using std::filesystem::u8path;
  GameSettings settings = defaultGameSettings;
  settings.setName("foo");
  settings.setMaster(BLANK_ESM);
  settings.setMasterlistSource("foo");
  Game game(GameSettings(settings), lootDataPath);

  EXPECT_EQ(settings.getId(), game.getSettings().getId());
  EXPECT_EQ(settings.getName(), game.getSettings().getName());
  EXPECT_EQ(settings.getFolderName(), game.getSettings().getFolderName());
  EXPECT_EQ(settings.getMasterFilename(),
            game.getSettings().getMasterFilename());
  EXPECT_EQ(settings.getMinimumHeaderVersion(),
            game.getSettings().getMinimumHeaderVersion());
  EXPECT_EQ(settings.getMasterlistSource(),
            game.getSettings().getMasterlistSource());
  EXPECT_EQ(settings.getGamePath(), game.getSettings().getGamePath());
  EXPECT_EQ(settings.getGameLocalPath(), game.getSettings().getGameLocalPath());

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  EXPECT_EQ(lootGamePath / "masterlist.yaml", game.getMasterlistPath());
  EXPECT_EQ(lootGamePath / "userlist.yaml", game.getUserlistPath());
  EXPECT_EQ(lootGamePath / "group_node_positions.bin",
            game.getGroupNodePositionsPath());
  EXPECT_EQ(lootGamePath / "old_messages.json", game.getOldMessagesPath());
}

TEST_P(GameTest, constructorShouldThrowIfGamePathWasNotGiven) {
  GameSettings settings =
      GameSettings(GetParam(), "").setGameLocalPath(localPath);
  EXPECT_THROW(Game(std::move(settings), ""), std::invalid_argument);
}

#ifndef _WIN32
TEST_P(
    GameTest,
    constructorShouldNotThrowOnLinuxIfLocalPathWasNotGivenAndGameIsMorrowind) {
  GameSettings settings =
      GameSettings(GetParam(), "folder").setGamePath(gamePath);

  if (GetParam() == GameId::tes3) {
    EXPECT_NO_THROW(Game(std::move(settings), lootDataPath));
  } else {
    EXPECT_THROW(Game(std::move(settings), lootDataPath), std::runtime_error);
  }
}
#else
TEST_P(GameTest, constructorShouldNotThrowOnWindowsIfLocalPathWasNotGiven) {
  GameSettings settings =
      GameSettings(GetParam(), "folder").setGamePath(gamePath);
  EXPECT_NO_THROW(Game(std::move(settings), lootDataPath));
}
#endif

TEST_P(GameTest, constructorShouldNotThrowIfGameAndLocalPathsAreNotEmpty) {
  EXPECT_NO_THROW(Game(GameSettings(defaultGameSettings), lootDataPath));
}

TEST_P(GameTest, initLootGameFolderShouldThrowIfTheLootDataPathIsEmpty) {
  using std::filesystem::u8path;

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_THROW(initLootGameFolder("", defaultGameSettings), std::runtime_error);

  EXPECT_FALSE(std::filesystem::exists(lootGamePath));
}

TEST_P(
    GameTest,
    initLootGameFolderShouldNotCreateAGameFolderIfTheLootDataPathIsNotEmpty) {
  using std::filesystem::u8path;

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
}

TEST_P(GameTest,
       initLootGameFolderShouldThrowIfTheLootGamePathExistsAndIsNotADirectory) {
  using std::filesystem::u8path;

  std::filesystem::create_directory(lootDataPath / "games");
  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());
  std::ofstream out(lootGamePath);
  out << "";
  out.close();

  ASSERT_TRUE(std::filesystem::exists(lootGamePath));
  ASSERT_FALSE(std::filesystem::is_directory(lootGamePath));
  EXPECT_ANY_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));
}

TEST_P(GameTest, initLootGameFolderShouldMoveTheLegacyGameFolderIfItExists) {
  using std::filesystem::u8path;

  auto legacyGamePath =
      lootDataPath / u8path(defaultGameSettings.getFolderName());
  std::filesystem::create_directory(legacyGamePath);
  std::ofstream out(legacyGamePath / "file.txt");
  out << "";
  out.close();

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());

  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  EXPECT_FALSE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath / "file.txt"));
}

TEST_P(
    GameTest,
    initLootGameFolderShouldNotMoveAFileWithTheSamePathAsTheLegacyGameFolder) {
  using std::filesystem::u8path;

  auto legacyGamePath =
      lootDataPath / u8path(defaultGameSettings.getFolderName());
  std::ofstream out(legacyGamePath);
  out << "";
  out.close();

  auto lootGamePath =
      lootDataPath / "games" / u8path(defaultGameSettings.getFolderName());

  ASSERT_FALSE(std::filesystem::exists(lootGamePath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  EXPECT_TRUE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::is_directory(lootGamePath));
}

TEST_P(
    GameTest,
    initLootGameFolderShouldCreateTheGamesFolderWhenItDoesNotExistAndMigratingALegacyGameFolder) {
  using std::filesystem::u8path;

  auto legacyGamePath =
      lootDataPath / u8path(defaultGameSettings.getFolderName());
  std::filesystem::create_directory(legacyGamePath);
  std::ofstream out(legacyGamePath / "file.txt");
  out << "";
  out.close();

  auto lootGamesPath = lootDataPath / "games";
  std::filesystem::remove_all(lootGamesPath);

  ASSERT_FALSE(std::filesystem::exists(lootGamesPath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  auto lootGamePath =
      lootGamesPath / u8path(defaultGameSettings.getFolderName());

  EXPECT_FALSE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath / "file.txt"));
}

TEST_P(GameTest, initLootGameFolderShouldMigrateTheSkyrimSEGameFolder) {
  using std::filesystem::u8path;

  if (GetParam() != GameId::tes5se) {
    return;
  }

  const auto legacyGamePath = lootDataPath / "SkyrimSE";
  std::filesystem::create_directory(legacyGamePath);
  std::ofstream out(legacyGamePath / "file.txt");
  out << "";
  out.close();

  const auto lootGamesPath = lootDataPath / "games";
  std::filesystem::remove_all(lootGamesPath);

  ASSERT_FALSE(std::filesystem::exists(lootGamesPath));
  EXPECT_NO_THROW(initLootGameFolder(lootDataPath, defaultGameSettings));

  const auto lootGamePath =
      lootGamesPath / u8path(defaultGameSettings.getFolderName());

  EXPECT_FALSE(std::filesystem::exists(legacyGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath));
  EXPECT_TRUE(std::filesystem::exists(lootGamePath / "file.txt"));
}

TEST_P(GameTest, checkInstallValidityShouldCheckThatRequirementsArePresent) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);
  setLoadOrder({{BLANK_ESM, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetRequirements({
      File(MISSING_ESP),
      File(BLANK_ESP),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                SourcedMessage{MessageType::error,
                               MessageSource::requirementMetadata,
                               "This plugin requires \"" +
                                   escapeMarkdownASCIIPunctuation(MISSING_ESP) +
                                   "\" to be installed, but it is missing."},
            }),
            messages);
}

TEST_P(GameTest,
       checkInstallValidityShouldHandleNonAsciiFileMetadataCorrectly) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP, NON_ASCII_ESP);
  copyPlugin(BLANK_ESP, u8"nonAsc\u00EDi.esp.ghost");

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetRequirements({
      File(NON_ASCII_ESP),
      File(u8"nonAsc\u00EDi.esp"),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_TRUE(messages.empty());
}

TEST_P(
    GameTest,
    checkInstallValidityShouldUseDisplayNamesInRequirementMessagesIfPresent) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);
  setLoadOrder({{BLANK_ESM, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetRequirements({
      File(MISSING_ESP, "foo"),
      File(BLANK_ESP),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(
      std::vector<SourcedMessage>({
          SourcedMessage{MessageType::error,
                         MessageSource::requirementMetadata,
                         "This plugin requires foo to be installed, but it "
                         "is missing."},
      }),
      messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldNotDisplayMoreThanOneRequirementMessageForAnyOneDisplayName) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);
  setLoadOrder({{BLANK_ESM, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetRequirements({
      File(MISSING_ESP, "foo"),
      File(MISSING_ESP, "foo", "file(\"master.esm\")"),
      File(BLANK_ESP),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(
      std::vector<SourcedMessage>({
          SourcedMessage{MessageType::error,
                         MessageSource::requirementMetadata,
                         "This plugin requires foo to be installed, but it "
                         "is missing."},
      }),
      messages);
}

TEST_P(GameTest,
       checkInstallValidityShouldAddAMessageForActiveIncompatiblePlugins) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);
  setLoadOrder({{BLANK_ESM, true}, {BLANK_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetIncompatibilities({
      File(MISSING_ESP),
      File(BLANK_ESP),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                SourcedMessage{MessageType::error,
                               MessageSource::incompatibilityMetadata,
                               "This plugin is incompatible with \"" +
                                   escapeMarkdownASCIIPunctuation(BLANK_ESP) +
                                   "\", but both are present."},
            }),
            messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldShowAMessageForIncompatibleNonPluginFilesThatArePresent) {
  copyPlugin(BLANK_ESM);
  setLoadOrder({{BLANK_ESM, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  std::string incompatibleFilename = "incompatible.txt";
  std::ofstream out(dataPath / incompatibleFilename);
  out.close();

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetIncompatibilities({
      File(incompatibleFilename),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                SourcedMessage{
                    MessageType::error,
                    MessageSource::incompatibilityMetadata,
                    "This plugin is incompatible with \"" +
                        escapeMarkdownASCIIPunctuation(incompatibleFilename) +
                        "\", but both are present."},
            }),
            messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldUseDisplayNamesInIncompatibilityMessagesIfPresent) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);
  setLoadOrder({{BLANK_ESM, true}, {BLANK_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetIncompatibilities({
      File(MISSING_ESP),
      File(BLANK_ESP, "foo"),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                SourcedMessage{MessageType::error,
                               MessageSource::incompatibilityMetadata,
                               "This plugin is incompatible with foo, but both "
                               "are present."},
            }),
            messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldNotDisplayMoreThanOneIncompatibilityMessageForAnyOneDisplayName) {
  copyPlugin(BLANK_ESM);
  setLoadOrder({{BLANK_ESM, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  std::string incompatibleFilename = "incompatible.txt";
  std::ofstream out(dataPath / incompatibleFilename);
  out.close();

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetIncompatibilities({
      File(incompatibleFilename, "test file"),
      File(incompatibleFilename, "test file", "file(\"master.esm\")"),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(
      std::vector<SourcedMessage>({
          SourcedMessage{MessageType::error,
                         MessageSource::incompatibilityMetadata,
                         "This plugin is incompatible with test file, but "
                         "both are present."},
      }),
      messages);
}

TEST_P(GameTest, checkInstallValidityShouldGenerateMessagesFromDirtyInfo) {
  copyPlugin(BLANK_ESM);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  const std::vector<MessageContent> detail = std::vector<MessageContent>({
      MessageContent("detail", MessageContent::DEFAULT_LANGUAGE),
  });

  metadata.SetDirtyInfo({
      PluginCleaningData(
          getBlankEsmCrc(), "utility1", detail, 0, 1, 2, "condition"),
      PluginCleaningData(0xDEADBEEF, "utility2", detail, 0, 5, 10, "condition"),
  });

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                toSourcedMessage(metadata.GetDirtyInfo()[0],
                                 MessageContent::DEFAULT_LANGUAGE),
                toSourcedMessage(metadata.GetDirtyInfo()[1],
                                 MessageContent::DEFAULT_LANGUAGE),
            }),
            messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldCheckIfAPluginsMastersAreAllPresentAndActiveIfNoFilterTagIsPresent) {
  copyPlugin(BLANK_DIFFERENT_ESM);
  copyPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);
  setLoadOrder({{BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);

  auto messages = game.checkInstallValidity(
      *game.getPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                SourcedMessage{
                    MessageType::error,
                    MessageSource::inactiveMaster,
                    "This plugin requires \\\"" +
                        escapeMarkdownASCIIPunctuation(BLANK_DIFFERENT_ESM) +
                        "\\\" to be active\\, but it is inactive\\."},
            }),
            messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldNotCheckIfAPluginsMastersAreAllActiveIfAFilterTagIsPresent) {
  copyPlugin(BLANK_DIFFERENT_ESM);
  copyPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);
  setLoadOrder({{BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);
  metadata.SetTags({Tag("Filter")});

  auto messages = game.checkInstallValidity(
      *game.getPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP), metadata, "en");
  EXPECT_TRUE(messages.empty());
}

TEST_P(
    GameTest,
    checkInstallValidityShouldNotCompareConditionsWhenCheckingIfAFilterTagIsPresent) {
  copyPlugin(BLANK_DIFFERENT_ESM);
  copyPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);
  setLoadOrder({{BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);
  metadata.SetTags({Tag("Filter", true, "file(\"master.esm\")")});

  auto messages = game.checkInstallValidity(
      *game.getPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP), metadata, "en");
  EXPECT_TRUE(messages.empty());
}

TEST_P(GameTest, checkInstallValidityShouldCheckThatAnEslIsValid) {
  if (GetParam() != GameId::tes5se) {
    return;
  }

  const auto blankEsl = "blank.esl";
  copyPlugin(BLANK_ESM, blankEsl);
  std::fstream out(
      dataPath / blankEsl,
      std::ios_base::in | std::ios_base::out | std::ios_base::binary);
  out.seekp(0x10619, std::ios_base::beg);
  out.put('\xFF');
  out.close();

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(false);

  auto messages = game.checkInstallValidity(
      *game.getPlugin(blankEsl), PluginMetadata(blankEsl), "en");
  EXPECT_EQ(
      std::vector<SourcedMessage>({
          SourcedMessage{
              MessageType::error,
              MessageSource::invalidLightPlugin,
              "This plugin contains records that have FormIDs outside the "
              "valid range for an ESL plugin\\. Using this plugin will cause "
              "irreversible damage to your game saves\\."},
      }),
      messages);
}

TEST_P(GameTest, checkInstallValidityShouldCheckThatAMediumPluginIsValid) {
  if (GetParam() != GameId::starfield) {
    return;
  }

  copyPlugin(BLANK_ESM);

  std::fstream out(
      dataPath / BLANK_ESM,
      std::ios_base::in | std::ios_base::out | std::ios_base::binary);
  out.seekp(0x09, std::ios_base::beg);
  out.put('\x04');
  out.seekp(0x10619, std::ios_base::beg);
  out.put('\xFF');
  out.close();

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(false);

  auto messages = game.checkInstallValidity(
      *game.getPlugin(BLANK_ESM), PluginMetadata(BLANK_ESM), "en");
  EXPECT_EQ(
      std::vector<SourcedMessage>({
          SourcedMessage{
              MessageType::error,
              MessageSource::invalidMediumPlugin,
              "This plugin contains records that have FormIDs outside the "
              "valid range for a medium plugin\\. Using this plugin will cause "
              "irreversible damage to your game saves\\."},
      }),
      messages);
}

TEST_P(
    GameTest,
    checkInstallValidityShouldCheckThatAPluginHeaderVersionIsNotLessThanTheMinimum) {
  copyPlugin(BLANK_ESM);

  Game game = createInitialisedGame();
  game.getSettings().setMinimumHeaderVersion(5.1f);
  game.loadAllInstalledPlugins(false);

  auto messages = game.checkInstallValidity(
      *game.getPlugin(BLANK_ESM), PluginMetadata(BLANK_ESM), "en");

  std::string messageText;
  if (GetParam() == GameId::tes3) {
    messageText =
        "This plugin has a header version of 1\\.2\\, which is less than the "
        "game\\'s minimum supported header version of 5\\.1\\.";
  } else if (GetParam() == GameId::tes4) {
    messageText =
        "This plugin has a header version of 0\\.8\\, which is less than the "
        "game\\'s minimum supported header version of 5\\.1\\.";
  } else {
    messageText =
        "This plugin has a header version of 0\\.94\\, which is less than the "
        "game\\'s minimum supported header version of 5\\.1\\.";
  }

  EXPECT_EQ(std::vector<SourcedMessage>(
                {SourcedMessage{MessageType::warn,
                                MessageSource::invalidHeaderVersion,
                                messageText}}),
            messages);
}

TEST_P(GameTest, checkInstallValidityShouldCheckThatAPluginGroupExists) {
  copyPlugin(BLANK_ESM);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetGroup("missing group");

  auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_EQ(std::vector<SourcedMessage>({
                SourcedMessage{
                    MessageType::error,
                    MessageSource::missingGroup,
                    "This plugin belongs to the group \\\"missing group\\\"\\, "
                    "which does not exist\\."},
            }),
            messages);
}

TEST_P(GameTest, checkInstallValidityShouldResolveExternalPluginPaths) {
  if (GetParam() != GameId::fo4) {
    // Only FO4 has external plugins.
    return;
  }

  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);

  loot::test::touch(gamePath / "appxmanifest.xml");
  const auto dlcPluginName = "DLCCoast.esm";
  const auto dlcDataPath = gamePath.parent_path().parent_path() /
                           "Fallout 4- Far Harbor (PC)" / "Content" / "Data";
  std::filesystem::create_directories(dlcDataPath);
  loot::test::touch(dlcDataPath / dlcPluginName);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetRequirements({
      File(dlcPluginName),
      File(BLANK_ESP),
  });

  const auto messages =
      game.checkInstallValidity(*game.getPlugin(BLANK_ESM), metadata, "en");
  EXPECT_TRUE(messages.empty());
}

TEST_P(
    GameTest,
    checkInstallValidityShouldWarnIfLightPluginIsPresentAndGameDoesNotSupportLightPlugins) {
  if (GetParam() != GameId::tes5se && GetParam() != GameId::tes5vr &&
      GetParam() != GameId::fo4 && GetParam() != GameId::fo4vr &&
      GetParam() != GameId::starfield) {
    return;
  }

  const auto blankEsl = "Blank.esl";
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESM, blankEsl);
  copyPlugin(BLANK_ESP);

  // Light-flag esm
  std::fstream out(
      dataPath / BLANK_ESM,
      std::ios_base::in | std::ios_base::out | std::ios_base::binary);
  out.seekp(0x09, std::ios_base::beg);
  out.put('\x02');
  out.close();
  // Light-flag esp
  out.open(dataPath / BLANK_ESP,
           std::ios_base::in | std::ios_base::out | std::ios_base::binary);
  out.seekp(0x09, std::ios_base::beg);
  out.put('\x02');
  out.close();

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  const auto eslMessages = game.checkInstallValidity(
      *game.getPlugin(blankEsl), PluginMetadata(blankEsl), "en");
  const auto esmMessages = game.checkInstallValidity(
      *game.getPlugin(BLANK_ESM), PluginMetadata(BLANK_ESM), "en");
  const auto espMessages = game.checkInstallValidity(
      *game.getPlugin(BLANK_ESP), PluginMetadata(BLANK_ESP), "en");

  if (GetParam() == GameId::tes5vr) {
    ASSERT_EQ(1, eslMessages.size());
    EXPECT_EQ(
        std::vector<SourcedMessage>({
            SourcedMessage{
                MessageType::error,
                MessageSource::lightPluginNotSupported,
                "\"Blank\\.esl\" is a light master, but [Skyrim VR ESL "
                "Support](https://www.nexusmods.com/skyrimspecialedition/"
                "mods/106712/) seems to be missing. Please ensure you have "
                "correctly installed [Skyrim VR ESL "
                "Support](https://www.nexusmods.com/skyrimspecialedition/"
                "mods/106712/) and all its requirements."},
        }),
        eslMessages);
    EXPECT_EQ(
        std::vector<SourcedMessage>({
            SourcedMessage{
                MessageType::error,
                MessageSource::lightPluginNotSupported,
                "\"Blank\\.esm\" is a light master, but [Skyrim VR ESL "
                "Support](https://www.nexusmods.com/skyrimspecialedition/"
                "mods/106712/) seems to be missing. Please ensure you have "
                "correctly installed [Skyrim VR ESL "
                "Support](https://www.nexusmods.com/skyrimspecialedition/"
                "mods/106712/) and all its requirements."},
        }),
        esmMessages);
    EXPECT_EQ(
        std::vector<SourcedMessage>({
            SourcedMessage{
                MessageType::error,
                MessageSource::lightPluginNotSupported,
                "\"Blank\\.esp\" is a light plugin, but [Skyrim VR ESL "
                "Support](https://www.nexusmods.com/skyrimspecialedition/"
                "mods/106712/) seems to be missing. Please ensure you have "
                "correctly installed [Skyrim VR ESL "
                "Support](https://www.nexusmods.com/skyrimspecialedition/"
                "mods/106712/) and all its requirements."},
        }),
        espMessages);
  } else if (GetParam() == GameId::fo4vr) {
    EXPECT_EQ(
        std::vector<SourcedMessage>({
            SourcedMessage{
                MessageType::error,
                MessageSource::lightPluginNotSupported,
                "\\\"Blank\\.esl\\\" is a \\.esl plugin\\, but the game does "
                "not support such plugins\\, and will not load it\\."},
        }),
        eslMessages);
    EXPECT_EQ(std::vector<SourcedMessage>({
                  SourcedMessage{
                      MessageType::warn,
                      MessageSource::lightPluginNotSupported,
                      "\\\"Blank\\.esm\\\" is flagged as a light master\\, but "
                      "the game does not support such plugins\\, and will load "
                      "it as a full master\\."},
              }),
              esmMessages);
    EXPECT_EQ(std::vector<SourcedMessage>({
                  SourcedMessage{
                      MessageType::warn,
                      MessageSource::lightPluginNotSupported,
                      "\\\"Blank\\.esp\\\" is flagged as a light plugin\\, but "
                      "the game does not support such plugins\\, and will load "
                      "it as a full plugin\\."},
              }),
              espMessages);
  } else {
    EXPECT_TRUE(eslMessages.empty());
    EXPECT_TRUE(esmMessages.empty());
    EXPECT_TRUE(espMessages.empty());
  }
}

TEST_P(
    GameTest,
    redatePluginsShouldRedatePluginsForSkyrimAndSkyrimSEAndDoNothingForOtherGames) {
  using std::filesystem::u8path;

  const std::vector<std::pair<std::string, bool>> loadOrder{
      {BLANK_ESM, false},
      {BLANK_DIFFERENT_ESM, false},
      {BLANK_ESP, false},
      {BLANK_DIFFERENT_ESP, false}};

  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_DIFFERENT_ESM);
  copyPlugin(BLANK_ESP, std::string(BLANK_ESP) + ".ghost");
  copyPlugin(BLANK_DIFFERENT_ESP);

  setLoadOrder(loadOrder);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  // First set reverse timestamps to be sure.
  auto time = std::filesystem::last_write_time(dataPath /
                                               u8path(loadOrder.front().first));
  for (size_t i = 1; i < loadOrder.size(); ++i) {
    auto pluginPath = dataPath / u8path(loadOrder[i].first);
    if (!std::filesystem::exists(pluginPath))
      pluginPath += ".ghost";

    std::filesystem::last_write_time(pluginPath,
                                     time - i * std::chrono::seconds(60));
    ASSERT_EQ(time - i * std::chrono::seconds(60),
              std::filesystem::last_write_time(pluginPath));
  }

  EXPECT_NO_THROW(game.redatePlugins());

  auto interval = std::chrono::seconds(60);
  if (GetParam() != GameId::tes5 && GetParam() != GameId::tes5se)
    interval *= -1;

  for (size_t i = 0; i < loadOrder.size(); ++i) {
    auto pluginPath = dataPath / u8path(loadOrder[i].first);
    if (!std::filesystem::exists(pluginPath))
      pluginPath += ".ghost";

    EXPECT_EQ(time + i * interval,
              std::filesystem::last_write_time(pluginPath));
  }
}

TEST_P(
    GameTest,
    loadAllInstalledPluginsWithHeadersOnlyTrueShouldLoadTheHeadersOfAllInstalledPlugins) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);

  Game game = createInitialisedGame();

  EXPECT_NO_THROW(game.loadAllInstalledPlugins(true));
  EXPECT_EQ(2, game.getPlugins().size());

  // Check that one plugin's header has been read.
  ASSERT_NO_THROW(game.getPlugin(BLANK_ESM));
  auto plugin = game.getPlugin(BLANK_ESM);
  EXPECT_EQ("5.0", plugin->GetVersion().value());

  // Check that only the header has been read.
  EXPECT_FALSE(plugin->GetCRC().has_value());
}

TEST_P(
    GameTest,
    loadAllInstalledPluginsWithHeadersOnlyFalseShouldFullyLoadAllInstalledPlugins) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_ESP);

  Game game = createInitialisedGame();

  EXPECT_NO_THROW(game.loadAllInstalledPlugins(false));
  EXPECT_EQ(2, game.getPlugins().size());

  // Check that one plugin's header has been read.
  ASSERT_NO_THROW(game.getPlugin(BLANK_ESM));
  auto plugin = game.getPlugin(BLANK_ESM);
  EXPECT_EQ("5.0", plugin->GetVersion().value());

  // Check that not only the header has been read.
  EXPECT_EQ(getBlankEsmCrc(), plugin->GetCRC().value());
}

TEST_P(GameTest,
       loadAllInstalledPluginsShouldNotGenerateWarningsForGhostedPlugins) {
  createMorrowindIni();

  copyPlugin(BLANK_ESM, std::string(BLANK_ESM) + ".ghost");

  Game game = createInitialisedGame();

  EXPECT_NO_THROW(game.loadAllInstalledPlugins(false));

  const auto messages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);

  EXPECT_EQ(1, messages.size());
  EXPECT_EQ("You have not sorted your load order this session\\.",
            game.getMessages(MessageContent::DEFAULT_LANGUAGE, false)[0].text);
}

TEST_P(GameTest, loadAllInstalledPluginsShouldLoadPluginsAtExternalPaths) {
  if (GetParam() != GameId::fo4) {
    // Only FO4 has external plugins.
    return;
  }

  loot::test::touch(gamePath / "appxmanifest.xml");
  const auto dlcPluginName = "DLCCoast.esm";
  const auto dlcDataPath = gamePath.parent_path().parent_path() /
                           "Fallout 4- Far Harbor (PC)" / "Content" / "Data";
  std::filesystem::create_directories(dlcDataPath);
  std::filesystem::copy(getSourcePluginsPath() / BLANK_ESM,
                        dlcDataPath / dlcPluginName);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  const auto plugin = game.getPlugin(dlcPluginName);

  EXPECT_NE(nullptr, plugin);
}

#ifdef _WIN32
TEST_P(
    GameTest,
    loadAllInstalledPluginsShouldLoadPluginsThatAreSymlinksForOnlyOpenMWAndOblivionRemastered) {
#ifdef __MINGW64__
  GTEST_SKIP()
      << "This test fails when built with MinGW and run in Wine 11.0 or "
         "Windows, due to a C++ exception with description \"filesystem error: "
         "cannot create directory symlink: Function not implemented\"";
#endif

  const auto symlinkPluginName = "Blank.symlink.esm";
  std::filesystem::create_symlink(getSourcePluginsPath() / BLANK_ESM,
                                  dataPath / symlinkPluginName);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  const auto plugin = game.getPlugin(symlinkPluginName);

  if (GetParam() == GameId::openmw ||
      GetParam() == GameId::oblivionRemastered) {
    EXPECT_NE(nullptr, plugin);
  } else {
    EXPECT_EQ(nullptr, plugin);
  }
}
#else
TEST_P(GameTest, loadAllInstalledPluginsShouldLoadPluginsThatAreSymlinks) {
  copyPlugin(BLANK_ESM);

  const auto symlinkPluginName = "Blank.symlink.esm";
  std::filesystem::create_symlink(dataPath / BLANK_ESM,
                                  dataPath / symlinkPluginName);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  const auto plugin = game.getPlugin(symlinkPluginName);

  EXPECT_NE(nullptr, plugin);
}
#endif

TEST_P(
    GameTest,
    loadAllInstalledPluginsShouldNotDuplicateReplaceExistingRemovedPluginWarnings) {
  createMorrowindIni();

  Game game = createInitialisedGame();

  const auto pluginName = "invalid.esm";
  copyPlugin(BLANK_ESM, pluginName);

  std::ofstream out(dataPath / pluginName, std::ios_base::app);
  out << "Not a valid plugin";
  out.close();

  game.loadAllInstalledPlugins(false);

  auto messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::removedPluginsCheck, messages[0].source);
  EXPECT_EQ(
      "LOOT has detected that \\\"invalid\\.esm\\\" is invalid and is now "
      "ignoring it\\.",
      messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);

  std::filesystem::rename(dataPath / pluginName, dataPath / "invalid.esp");

  game.loadAllInstalledPlugins(false);

  messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::removedPluginsCheck, messages[0].source);
  EXPECT_EQ(
      "LOOT has detected that \\\"invalid\\.esp\\\" is invalid and is now "
      "ignoring it\\.",
      messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);
}

TEST_P(GameTest, pluginsShouldNotBeFullyLoadedByDefault) {
  Game game = createInitialisedGame();

  EXPECT_FALSE(game.arePluginsFullyLoaded());
}

TEST_P(GameTest, pluginsShouldNotBeFullyLoadedAfterLoadingHeadersOnly) {
  Game game = createInitialisedGame();

  ASSERT_NO_THROW(game.loadAllInstalledPlugins(true));

  EXPECT_FALSE(game.arePluginsFullyLoaded());
}

TEST_P(GameTest, pluginsShouldBeFullyLoadedAfterFullyLoadingThem) {
  Game game = createInitialisedGame();

  ASSERT_NO_THROW(game.loadAllInstalledPlugins(false));

  EXPECT_TRUE(game.arePluginsFullyLoaded());
}

TEST_P(GameTest,
       supportsLightPluginsShouldReturnTrueForSkyrimVRIfSKSEPluginIsInstalled) {
  Game game = createInitialisedGame();
  const auto gameId = game.getSettings().getId();

  if (gameId == GameId::tes5se || gameId == GameId::fo4 ||
      gameId == GameId::starfield) {
    EXPECT_TRUE(game.supportsLightPlugins());
  } else {
    EXPECT_FALSE(game.supportsLightPlugins());
  }

  loot::test::touch(dataPath / "SKSE" / "Plugins" / "skyrimvresl.dll");
  game.loadAllInstalledPlugins(true);

  if (gameId == GameId::tes5se || gameId == GameId::tes5vr ||
      gameId == GameId::fo4 || gameId == GameId::starfield) {
    EXPECT_TRUE(game.supportsLightPlugins());
  } else {
    EXPECT_FALSE(game.supportsLightPlugins());
  }
}

TEST_P(GameTest,
       GetActiveLoadOrderIndexShouldReturnNulloptForAPluginThatIsNotActive) {
  copyPlugin(BLANK_ESP);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  auto index = game.getActiveLoadOrderIndex(*game.getPlugin(BLANK_ESP),
                                            game.getLoadOrder());
  EXPECT_FALSE(index.has_value());
}

TEST_P(
    GameTest,
    GetActiveLoadOrderIndexShouldReturnTheLoadOrderIndexOmittingInactivePlugins) {
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_DIFFERENT_ESM);
  copyPlugin(BLANK_MASTER_DEPENDENT_ESM);
  copyPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP);
  setLoadOrder({{BLANK_DIFFERENT_ESM, true},
                {BLANK_ESM, true},
                {BLANK_MASTER_DEPENDENT_ESM, false},
                {BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  auto index = game.getActiveLoadOrderIndex(
      *game.getPlugin(BLANK_MASTER_DEPENDENT_ESM), game.getLoadOrder());
  EXPECT_FALSE(index.has_value());

  index = game.getActiveLoadOrderIndex(*game.getPlugin(BLANK_ESM),
                                       game.getLoadOrder());
  EXPECT_EQ(1, index.value());

  index = game.getActiveLoadOrderIndex(
      *game.getPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESP),
      game.getLoadOrder());
  EXPECT_EQ(2, index.value());
}

TEST_P(
    GameTest,
    GetActiveLoadOrderIndexShouldCaseInsensitivelyCompareNonAsciiPluginNamesCorrectly) {
  copyPlugin(BLANK_ESP, NON_ASCII_ESP);
  setLoadOrder({{NON_ASCII_ESP, true}});

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  auto index = game.getActiveLoadOrderIndex(*game.getPlugin(NON_ASCII_ESP),
                                            {u8"non\u00E1scii.esp"});
  EXPECT_EQ(0, index.value());
}

TEST_P(GameTest, setLoadOrderWithoutLoadedPluginsShouldIgnoreCurrentState) {
  const std::vector<std::pair<std::string, bool>> initialLoadOrder{
      {BLANK_ESM, true},
      {BLANK_DIFFERENT_ESM, false},
      {BLANK_ESP, true},
      {BLANK_DIFFERENT_ESP, false},
  };

  for (const auto& [plugin, isActive] : initialLoadOrder) {
    copyPlugin(plugin);
  }

  setLoadOrder(initialLoadOrder);

  Game game = createInitialisedGame();

  ASSERT_TRUE(findLoadOrderBackups(game).empty());

  ASSERT_NO_THROW(game.setLoadOrder(
      {BLANK_DIFFERENT_ESM, BLANK_ESM, BLANK_DIFFERENT_ESP, BLANK_ESP}));

  const auto paths = findLoadOrderBackups(game);
  ASSERT_EQ(1, paths.size());

  const auto loadOrder = readBackedUpLoadOrder(paths[0]);

  EXPECT_TRUE(loadOrder.empty());
}

TEST_P(GameTest, setLoadOrderShouldCreateABackupOfTheCurrentLoadOrder) {
  const std::vector<std::pair<std::string, bool>> initialLoadOrder{
      {BLANK_ESM, true},
      {BLANK_DIFFERENT_ESM, false},
      {BLANK_ESP, true},
      {BLANK_DIFFERENT_ESP, false},
  };

  for (const auto& [plugin, isActive] : initialLoadOrder) {
    copyPlugin(plugin);
  }

  setLoadOrder(initialLoadOrder);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  ASSERT_TRUE(findLoadOrderBackups(game).empty());

  const auto initialLoadOrderFromGame = game.getLoadOrder();
  ASSERT_NO_THROW(game.setLoadOrder(
      {BLANK_DIFFERENT_ESM, BLANK_ESM, BLANK_DIFFERENT_ESP, BLANK_ESP}));

  const auto paths = findLoadOrderBackups(game);
  ASSERT_EQ(1, paths.size());

  const auto loadOrder = readBackedUpLoadOrder(paths[0]);

  EXPECT_EQ(initialLoadOrderFromGame, loadOrder);
}

TEST_P(GameTest, setLoadOrderShouldKeepTheTenNewestBackups) {
  constexpr auto SLEEP_DURATION = std::chrono::milliseconds(1);

  const std::vector<std::string> loadOrderToSet{
      BLANK_DIFFERENT_ESM, BLANK_ESM, BLANK_DIFFERENT_ESP, BLANK_ESP};

  for (const auto& plugin : loadOrderToSet) {
    copyPlugin(plugin);
  }

  Game game = createInitialisedGame();

  auto backupPaths = findLoadOrderBackups(game);
  ASSERT_TRUE(backupPaths.empty());

  for (size_t i = 0; i < 10; i += 1) {
    ASSERT_NO_THROW(game.setLoadOrder(loadOrderToSet));

    const auto newBackupPaths = findLoadOrderBackups(game);
    EXPECT_EQ(backupPaths,
              std::vector<std::filesystem::path>(newBackupPaths.begin(),
                                                 newBackupPaths.end() - 1));

    backupPaths = newBackupPaths;

    // Backup files are distinguished using millisecond-precision timestamps, so
    // make sure there's at least 1 ms between the creation of each.
    std::this_thread::sleep_for(SLEEP_DURATION);
  }

  ASSERT_NO_THROW(game.setLoadOrder(loadOrderToSet));
  const auto newBackupPaths = findLoadOrderBackups(game);
  EXPECT_EQ(std::vector<std::filesystem::path>(backupPaths.begin() + 1,
                                               backupPaths.end()),
            std::vector<std::filesystem::path>(newBackupPaths.begin(),
                                               newBackupPaths.end() - 1));
}

TEST_P(GameTest, aMessageShouldBeCachedByDefault) {
  Game game = createInitialisedGame();

  const auto messageCount =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false).size();

  ASSERT_EQ(1, messageCount);
}

TEST_P(GameTest, sortPluginsShouldSupportPluginsAtExternalPaths) {
  if (GetParam() != GameId::fo4) {
    // Only FO4 has external plugins.
    return;
  }

  loot::test::touch(gamePath / "appxmanifest.xml");
  const auto dlcPluginName = "DLCCoast.esm";
  const auto dlcDataPath = gamePath.parent_path().parent_path() /
                           "Fallout 4- Far Harbor (PC)" / "Content" / "Data";
  std::filesystem::create_directories(dlcDataPath);
  std::filesystem::copy(getSourcePluginsPath() / BLANK_ESM,
                        dlcDataPath / dlcPluginName);

  std::vector<std::string> expectedLoadOrder{
      dlcPluginName,
      BLANK_ESM,
      BLANK_DIFFERENT_ESM,
      BLANK_MASTER_DEPENDENT_ESM,
      BLANK_DIFFERENT_MASTER_DEPENDENT_ESM,
      BLANK_ESP,
      BLANK_DIFFERENT_ESP,
      BLANK_MASTER_DEPENDENT_ESP,
      BLANK_DIFFERENT_MASTER_DEPENDENT_ESP,
      BLANK_PLUGIN_DEPENDENT_ESP,
      BLANK_DIFFERENT_PLUGIN_DEPENDENT_ESP,
      NON_ASCII_ESP};

  for (const auto& pluginName : expectedLoadOrder) {
    if (pluginName == dlcPluginName) {
      continue;
    } else if (pluginName == NON_ASCII_ESP) {
      copyPlugin(BLANK_ESP, NON_ASCII_ESP);
    } else {
      copyPlugin(pluginName);
    }
  }

  setLoadOrder({
      {BLANK_ESM, true},
      {BLANK_DIFFERENT_ESM, false},
      {BLANK_MASTER_DEPENDENT_ESM, false},
      {BLANK_DIFFERENT_MASTER_DEPENDENT_ESM, false},
      {BLANK_ESP, false},
      {BLANK_DIFFERENT_ESP, false},
      {BLANK_MASTER_DEPENDENT_ESP, false},
      {BLANK_DIFFERENT_MASTER_DEPENDENT_ESP, true},
      {BLANK_PLUGIN_DEPENDENT_ESP, false},
      {BLANK_DIFFERENT_PLUGIN_DEPENDENT_ESP, false},
      {NON_ASCII_ESP, true},
  });

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  const auto loadOrder = game.sortPlugins();

  EXPECT_EQ(std::vector<std::string>(expectedLoadOrder), loadOrder);
}

TEST_P(GameTest,
       sortPluginsShouldReplaceExistingCyclicInteractionErrorMessages) {
  createMorrowindIni();
  copyPlugin(BLANK_ESM);
  copyPlugin(BLANK_MASTER_DEPENDENT_ESM);
  copyPlugin(BLANK_DIFFERENT_ESM);
  copyPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESM);

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  PluginMetadata metadata(BLANK_ESM);
  metadata.SetLoadAfterFiles({File(BLANK_MASTER_DEPENDENT_ESM)});
  game.addUserMetadata(metadata);

  game.sortPlugins();

  auto messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::cyclicInteraction, messages[0].source);
  EXPECT_EQ(
      "Cyclic interaction detected between \"Blank \\- Master "
      "Dependent\\.esm\" and \"Blank\\.esm\": \n\nBlank - Master "
      "Dependent.esm\\\n&emsp;[User Load "
      "After]\\\nBlank.esm\\\n&emsp;[Master]\\\nBlank - Master Dependent.esm",
      messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);

  game.clearUserMetadata(BLANK_ESM);
  metadata = PluginMetadata(BLANK_DIFFERENT_ESM);
  metadata.SetLoadAfterFiles({File(BLANK_DIFFERENT_MASTER_DEPENDENT_ESM)});
  game.addUserMetadata(metadata);

  game.sortPlugins();

  messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::cyclicInteraction, messages[0].source);
  EXPECT_EQ(
      "Cyclic interaction detected between \"Blank \\- Different Master "
      "Dependent\\.esm\" and \"Blank \\- Different\\.esm\": \n\nBlank - "
      "Different Master Dependent.esm\\\n&emsp;[User Load After]\\\nBlank - "
      "Different.esm\\\n&emsp;[Master]\\\nBlank - Different Master "
      "Dependent.esm",
      messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);
}

TEST_P(GameTest, sortPluginsShouldReplaceExistingUndefinedGroupErrorMessages) {
  createMorrowindIni();

  Game game = createInitialisedGame();
  game.loadAllInstalledPlugins(true);

  game.setUserGroups({Group("B", {"A"})});

  game.sortPlugins();

  auto messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::missingGroup, messages[0].source);
  EXPECT_EQ("The group \\\"A\\\" does not exist\\.", messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);

  game.setUserGroups({Group("D", {"C"})});

  game.sortPlugins();

  messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::missingGroup, messages[0].source);
  EXPECT_EQ("The group \\\"C\\\" does not exist\\.", messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);
}

TEST_P(GameTest, sortPluginsShouldReplaceExistingMissingPluginErrorMessages) {
  if (GetParam() != GameId::tes3) {
    return;
  }

  createMorrowindIni();

  const auto blankEsmBak = "Blank.esm.bak";

  copyPlugin(BLANK_ESM, blankEsmBak);
  copyPlugin(BLANK_MASTER_DEPENDENT_ESM);
  copyPlugin(BLANK_DIFFERENT_MASTER_DEPENDENT_ESM);

  Game game = createInitialisedGame();

  game.loadAllInstalledPlugins(true);
  game.sortPlugins();

  const auto expectedText =
      "Sorting failed because there is at least one installed plugin that "
      "depends on at least one plugin that is not installed\\.";

  auto messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::missingMaster, messages[0].source);
  EXPECT_EQ(expectedText, messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);

  std::filesystem::rename(dataPath / blankEsmBak, dataPath / BLANK_ESM);
  copyPlugin(BLANK_DIFFERENT_ESM, blankEsmBak);

  game.loadAllInstalledPlugins(true);
  game.sortPlugins();

  messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::missingMaster, messages[0].source);
  EXPECT_EQ(expectedText, messages[0].text);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);
}

TEST_P(GameTest,
       incrementLoadOrderSortCountShouldSupressTheDefaultCachedMessage) {
  Game game = createInitialisedGame();
  game.getSortCount().increment();

  const auto messages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);

  EXPECT_TRUE(messages.empty());
}

TEST_P(GameTest,
       decrementingLoadOrderSortCountToZeroShouldShowTheDefaultCachedMessage) {
  Game game = createInitialisedGame();
  auto expectedMessages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);
  game.getSortCount().increment();
  game.getSortCount().decrement();

  EXPECT_EQ(expectedMessages,
            game.getMessages(MessageContent::DEFAULT_LANGUAGE, false));
}

TEST_P(
    GameTest,
    decrementingLoadOrderSortCountThatIsAlreadyZeroShouldShowTheDefaultCachedMessage) {
  Game game = createInitialisedGame();
  auto expectedMessages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);
  game.getSortCount().decrement();

  EXPECT_EQ(expectedMessages,
            game.getMessages(MessageContent::DEFAULT_LANGUAGE, false));
}

TEST_P(
    GameTest,
    decrementingLoadOrderSortCountToANonZeroValueShouldSupressTheDefaultCachedMessage) {
  Game game = createInitialisedGame();
  game.getSortCount().increment();
  game.getSortCount().increment();
  game.getSortCount().decrement();

  const auto messages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);

  EXPECT_TRUE(messages.empty());
}

#ifndef _WIN32
TEST_P(GameTest,
       getMessagesShouldIncludeCaseSensitivityWarningIfParameterIsTrue) {
  Game game = createInitialisedGame();
  const auto messages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, true);

  EXPECT_EQ(3, messages.size());
  EXPECT_EQ("You have not sorted your load order this session\\.",
            messages[0].text);
  EXPECT_TRUE(boost::contains(
      messages[1].text, "is installed in a case\\-sensitive location\\."));
  EXPECT_TRUE(boost::contains(
      messages[2].text,
      "local application data is stored in a case\\-sensitive location\\."));
}

TEST_P(GameTest,
       getMessagesShouldIncludeCaseSensitivityWarningIfParameterIsFalse) {
  Game game = createInitialisedGame();
  const auto messages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);

  EXPECT_EQ(1, messages.size());
  EXPECT_EQ("You have not sorted your load order this session\\.",
            messages[0].text);
}
#endif

TEST_P(GameTest, appendingMessagesShouldStoreThemInTheGivenOrder) {
  Game game = createInitialisedGame();
  std::vector<SourcedMessage> messages({
      SourcedMessage{MessageType::say, MessageSource::messageMetadata, "1"},
      SourcedMessage{MessageType::error, MessageSource::messageMetadata, "2"},
  });
  for (const auto& message : messages) {
    game.appendMessage(message);
  }

  const auto gameMessages =
      game.getMessages(MessageContent::DEFAULT_LANGUAGE, false);

  ASSERT_EQ(3, gameMessages.size());
  EXPECT_EQ(messages[0], gameMessages[0]);
  EXPECT_EQ(messages[1], gameMessages[1]);
}

TEST_P(GameTest, loadMetadataShouldLoadMasterlistAndUserMetadata) {
  Game game = createInitialisedGame();

  using std::endl;
  std::ofstream out(game.getMasterlistPath());
  out << "groups:" << endl << "- name: A" << endl;
  out.close();

  out.open(game.getUserlistPath());
  out << "plugins:" << endl
      << "- name: Blank.esp" << endl
      << "  group: A" << endl;
  out.close();

  game.loadMetadata("");

  std::vector<Group> expectedMasterlistGroups{
      Group("default"),
      Group("A"),
  };

  std::vector<Group> expectedUserGroups{Group("default")};

  EXPECT_EQ(expectedMasterlistGroups, game.getMasterlistGroups());
  EXPECT_FALSE(game.getMasterlistMetadata("Blank.esp").has_value());
  EXPECT_EQ(expectedUserGroups, game.getUserGroups());
  EXPECT_EQ("A", game.getUserMetadata("Blank.esp").value().GetGroup().value());
}

TEST_P(GameTest,
       loadMetadataShouldRecoverRemovedMasterlistGroupsAsUserMetadata) {
  createMorrowindIni();
  copyPlugin(BLANK_ESP);

  Game game = createInitialisedGame();

  game.loadAllInstalledPlugins(true);

  using std::endl;
  std::ofstream out(game.getMasterlistPath());
  out << "groups:" << endl
      << "- name: A" << endl  // Unreferenced
      << "- name: B" << endl  // Referenced by plugin
      << "- name: C" << endl  // Extended in user metadata, and referenced in
                              // masterlist and user 'after' metadata
      << "- name: D" << endl  // Unreferenced, but references groups also
                              // referenced by user 'after' metadata
      << "  after: [B, C, default]" << endl
      << "- name: E" << endl  // Extended in user metadata
      << "  after: [default]" << endl
      << "- name: F" << endl  // Referenced by user 'after' metadata
      << "- name: H" << endl  // Referenced by masterlist 'after' metadata
      << "- name: I" << endl  // Referenced by masterlist 'after' metadata
      << "- name: J" << endl  // Referenced by user 'after' metadata
      << "  after: [H, I]" << endl;
  out.close();

  out.open(game.getUserlistPath());
  out << "groups:" << endl
      << "- name: C" << endl
      << "- name: E" << endl
      << "  after: [C]" << endl
      << "- name: G" << endl
      << "  after: [F]" << endl
      << "- name: K" << endl
      << "  after: [J]" << endl
      << "plugins:" << endl
      << "- name: " << BLANK_ESP << endl
      << "  group: B" << endl;
  out.close();

  game.loadMetadata("");

  out.open(game.getMasterlistPath());
  out << "groups: []" << endl;
  out.close();

  game.loadMetadata("");

  std::vector<Group> expectedMasterlistGroups{Group("default")};
  std::vector<Group> expectedUserGroups{
      Group("default"),
      Group("C"),
      Group("E", {"default", "C"}),
      Group("G", {"F (Recovered)"}),
      Group("K", {"J (Recovered)"}),
      Group("B (Recovered)"),
      Group("D (Recovered)", {"B (Recovered)", "C", "default"}),
      Group("F (Recovered)"),
      Group("H (Recovered)"),
      Group("I (Recovered)"),
      Group("J (Recovered)", {"H (Recovered)", "I (Recovered)"}),
  };

  EXPECT_EQ(expectedMasterlistGroups, game.getMasterlistGroups());
  EXPECT_FALSE(game.getMasterlistMetadata(BLANK_ESP).has_value());
  EXPECT_EQ(expectedUserGroups, game.getUserGroups());
  EXPECT_EQ("B (Recovered)",
            game.getUserMetadata(BLANK_ESP).value().GetGroup().value());

  std::vector<SourcedMessage> expectedMessages{
      recoveredGroupMessage("B"),
      recoveredGroupMessage("D"),
      recoveredGroupMessage("F"),
      recoveredGroupMessage("H"),
      recoveredGroupMessage("I"),
      recoveredGroupMessage("J"),
      SourcedMessage{
          MessageType::warn,
          MessageSource::recoveredGroupDetected,
          translate(
              "One or more groups with names that end with \" "
              "(Recovered)\" were found in your group assignments. Please "
              "check your setup, and either reassign affected plugins to "
              "masterlist groups, or rename the user groups to not include "
              "the \"(Recovered)\" suffix in their names.")},
      SourcedMessage{MessageType::warn,
                     MessageSource::unsortedLoadOrderCheck,
                     "You have not sorted your load order this session\\."}};

  EXPECT_EQ(expectedMessages, game.getMessages("en", false));
}

TEST_P(GameTest, loadMetadataCannotUpdateUserMetadataForNonLoadedPlugins) {
  Game game = createInitialisedGame();

  using std::endl;
  std::ofstream out(game.getMasterlistPath());
  out << "groups:" << endl << "- name: A" << endl;
  out.close();

  out.open(game.getUserlistPath());
  out << "plugins:" << endl
      << "- name: " << BLANK_ESP << endl
      << "  group: A" << endl;
  out.close();

  game.loadMetadata("");

  out.open(game.getMasterlistPath());
  out << "groups: []" << endl;
  out.close();

  game.loadMetadata("");

  std::vector<Group> expectedGroups{Group("default")};

  EXPECT_EQ(expectedGroups, game.getMasterlistGroups());
  EXPECT_FALSE(game.getMasterlistMetadata(BLANK_ESP).has_value());
  EXPECT_EQ(expectedGroups, game.getUserGroups());

  EXPECT_EQ("A", game.getUserMetadata(BLANK_ESP).value().GetGroup().value());
}

TEST_P(GameTest,
       loadMetadataShouldReplaceExistingMetadataParsingErrorMessages) {
  Game game = createInitialisedGame();

  std::ofstream out(game.getMasterlistPath());
  out << "Not a valid metadata file";
  out.close();

  game.loadMetadata("");

  auto messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::parsingMetadataFailed, messages[0].source);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);

  std::filesystem::rename(game.getMasterlistPath(), game.getUserlistPath());

  game.loadMetadata("");

  messages = game.getMessages("en", false);
  ASSERT_EQ(2, messages.size());
  EXPECT_EQ(MessageSource::parsingMetadataFailed, messages[0].source);
  EXPECT_EQ(MessageSource::unsortedLoadOrderCheck, messages[1].source);
}
}

#endif
